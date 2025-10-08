mod data_reader;
mod data_writer;

use data_reader::DataReader;
use data_writer::DataWriter;
fn main() {
    let filename = "hindmarsh-rose.csv";
    let e = 3.0;
    let mut sent = true;

    let mut reader = data_reader::DataReaderPipe::new();
    let mut writer = data_writer::DataWriterPipe::new();
    let mut writer_csv = data_writer::DataWriterCsv::new(filename.to_string());

    let mut values = reader.inter_loop();
    loop {
        if let data_reader::DataReaderMessages::Values(x, y, z, time) = values {
            writer_csv.inter_loop(vec![x, y, z, time].into_iter());

            if time > 5000.0 && time < 5001.0 {
                writer.inter_loop(vec![e].into_iter());
                sent = false;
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
