use std::fs::File;
use std::fs::OpenOptions;
use std::fs::metadata;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::thread;
use std::time::Duration;

pub enum DataReaderMessages {
    Values(f64, f64, f64, f64, f64),
    BadParsing,
    EndOfFile,
    FileNotExist,
}

pub struct DataReaderPipe {
    fifo: File,
}
pub trait DataReader {
    fn inter_loop(&mut self) -> DataReaderMessages;
    fn after_loop(&self);
}

impl DataReaderPipe {
    pub fn new() -> Self {
        let fifo_path = "/tmp/hindmarsh_rose_fifo";

        while metadata(fifo_path).is_err() {
            thread::sleep(Duration::from_millis(100));
        }

        let fifo = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(fifo_path)
            .expect("DataReaderPipe Error: failed to open FIFO for reading");

        Self { fifo }
    }
}

impl DataReader for DataReaderPipe {
    fn inter_loop(&mut self) -> DataReaderMessages {
        let mut buf = [0u8; 4096];
        match self.fifo.read(&mut buf) {
            Ok(0) => {
                return DataReaderMessages::EndOfFile;
                // Writer closed .
            }
            Ok(n) => {
                // Got data; process it
                let msg = String::from_utf8_lossy(&buf[..n]);
                let parts: Vec<&str> = msg.trim().split(',').collect();

                if parts.len() == 5 {
                    match (
                        parts[0].trim().parse::<f64>(),
                        parts[1].trim().parse::<f64>(),
                        parts[2].trim().parse::<f64>(),
                        parts[3].trim().parse::<f64>(),
                        parts[4].trim().parse::<f64>(),
                    ) {
                        (Ok(a), Ok(b), Ok(c), Ok(d), Ok(e)) => {
                            return DataReaderMessages::Values(a, b, c, d, e); // or store them however you want
                        }
                        _ => eprintln!("Parse error in line: '{msg}'"),
                    }
                }
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                // No data right now — just continue immediately
            }
            Err(e) => {
                eprintln!("read error: {e}");
            }
        }
        DataReaderMessages::BadParsing
    }
    fn after_loop(&self) {}
}
