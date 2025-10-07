mod data_reader;
mod data_writer;

use data_reader::DataReader;
use data_writer::DataWriter;
fn main() {
    let mut reader = data_reader::DataReaderPipe::new();
    let mut writer = data_writer::DataWriterPipe::new();

    let mut values = reader.inter_loop();
    loop {
        if let data_reader::DataReaderMessages::Values(x, y, z, time) = values {
            println!("{},{},{},{}", x, y, z, time);
        }

        values = reader.inter_loop();

        if let data_reader::DataReaderMessages::EndOfFile = values {
            break;
        }
    }

    writer.after_loop();
    reader.after_loop();
}
