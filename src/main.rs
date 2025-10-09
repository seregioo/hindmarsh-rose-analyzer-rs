// mod data_reader;
// mod data_writer;
//
// use data_reader::DataReader;
// use data_writer::DataWriter;
use model_data_io::DataArgument;
use model_data_io::data_reader::{self, DataReader};
use model_data_io::data_writer::{self, DataWriter};

fn main() {
    let filename = "hindmarsh-rose.csv";
    let fifo_reader_path = "/tmp/hindmarsh_rose_fifo".to_string();
    let fifo_writer_path = "/tmp/hindmarsh_rose_analyzer_fifo".to_string();
    let new_e = 3.0;

    let mut reader = data_reader::DataReaderFifo::new(fifo_reader_path);
    let mut writer = data_writer::DataWriterFifo::new(fifo_writer_path);
    let mut writer_csv = data_writer::DataWriterCsv::new(filename.to_string());

    let mut values = reader.inter_loop();
    loop {
        if let data_reader::DataReaderMessages::Values(vec_values) = values {
            for line_value in &vec_values {
                writer_csv.inter_loop(line_value);
            }

            let possible_val_last = vec_values.iter().last();
            if let Some(val_last) = possible_val_last {
                let time = val_last[3].get_value();

                if time > 5000.0 && time < 5002.0 {
                    writer.inter_loop(&vec![DataArgument::new("e".to_string(), new_e)]);
                }
            }
        }
        values = reader.inter_loop();
        if let data_reader::DataReaderMessages::EndOfFile = values {
            break;
        }
    }

    writer.after_loop();
    writer_csv.after_loop();
    reader.after_loop();
}
