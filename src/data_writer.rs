use std::ffi::CString;
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::Write;

pub struct DataWriterPipe {
    fifo_path: String,
    fifo: File,
}
pub trait DataWriter {
    fn inter_loop(&mut self, e: f64);
    fn after_loop(&mut self);
}

impl DataWriterPipe {
    pub fn new() -> Self {
        let fifo_path = "/tmp/hindmarsh_rose_analyzer_fifo";

        let _ = std::fs::remove_file(fifo_path);

        let c_path = CString::new(fifo_path).unwrap();

        unsafe {
            if libc::mkfifo(c_path.as_ptr(), 0o600) != 0 {
                eprintln!("mkfifo failed");
                eprintln!("DataWriterPipe Error: mkfifo failed");
                std::process::exit(1);
            }
        }

        let fifo = OpenOptions::new()
            .write(true)
            .open(fifo_path)
            .expect("DataWriterPipe Error: failed to open FIFO for writing");

        Self {
            fifo_path: fifo_path.to_string(),
            fifo,
        }
    }
}

impl DataWriter for DataWriterPipe {
    fn inter_loop(&mut self, e: f64) {
        self.fifo.write_all(format!("{e}\n").as_bytes()).unwrap();
    }
    fn after_loop(&mut self) {
        let _ = std::fs::remove_file(&self.fifo_path);
    }
}
