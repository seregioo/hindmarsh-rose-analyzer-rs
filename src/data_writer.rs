use polars_core::prelude::*;
use polars_io::prelude::*;
use std::ffi::CString;
use std::fs::OpenOptions;
use std::fs::{self, File};
use std::io::Write;

pub struct DataWriterCsv {
    filename: String,
    data_keeper: Vec<Vec<f64>>,
}

pub struct DataWriterPipe {
    fifo_path: String,
    fifo: File,
}
pub trait DataWriter {
    fn inter_loop(&mut self, values: impl Iterator<Item = f64>);
    fn after_loop(&mut self);
}

impl DataWriterCsv {
    pub fn new(filename: String) -> Self {
        Self {
            filename,
            data_keeper: Vec::new(),
        }
    }
}

impl DataWriter for DataWriterCsv {
    fn inter_loop(&mut self, values: impl Iterator<Item = f64>) {
        for (i, value) in values.enumerate() {
            if i >= self.data_keeper.len() {
                self.data_keeper.resize_with(i + 1, Vec::new);
            }
            self.data_keeper[i].push(value)
        }
    }
    fn after_loop(&mut self) {
        fs::create_dir_all("data/").unwrap();

        let mut file =
            File::create("data/".to_string() + &self.filename).expect("could not create file");

        let s1 = Column::new("x".into(), &self.data_keeper[0]);
        let s2 = Column::new("y".into(), &self.data_keeper[1]);
        let s3 = Column::new("z".into(), &self.data_keeper[2]);
        let s4 = Column::new("time".into(), &self.data_keeper[3]);
        let s5 = Column::new("e".into(), &self.data_keeper[4]);

        let df: PolarsResult<DataFrame> = DataFrame::new(vec![s1, s2, s3, s4, s5]);

        let mut df = df.unwrap();

        let _ = CsvWriter::new(&mut file)
            .include_header(true)
            .with_separator(b',')
            .finish(&mut df);
    }
}

impl DataWriterPipe {
    pub fn new() -> Self {
        let fifo_path = "/tmp/hindmarsh_rose_analyzer_fifo";

        let _ = std::fs::remove_file(fifo_path);

        let c_path = CString::new(fifo_path).unwrap();

        unsafe {
            if libc::mkfifo(c_path.as_ptr(), 0o600) != 0 {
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
    fn inter_loop(&mut self, values: impl Iterator<Item = f64>) {
        let mut string_to_send = String::new();

        let mut iter = values.peekable();
        while let Some(value) = iter.next() {
            let is_last = iter.peek().is_none();
            if is_last {
                string_to_send.push_str(&(value.to_string() + "\n"));
            } else {
                string_to_send.push_str(&(value.to_string() + ","));
            }
            self.fifo.write_all(string_to_send.as_bytes()).unwrap();
        }
    }

    fn after_loop(&mut self) {
        let _ = std::fs::remove_file(&self.fifo_path);
    }
}
