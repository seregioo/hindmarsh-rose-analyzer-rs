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
    let filename_firsts = "hindmarsh-rose-firsts.csv";
    let filename_lasts = "hindmarsh-rose-lasts.csv";
    let fifo_reader_path = "/tmp/hindmarsh_rose_fifo".to_string();
    let fifo_writer_path = "/tmp/hindmarsh_rose_analyzer_fifo".to_string();
    let e_reduce = 0.01;
    let n_bursts = 5;

    let mut reader = data_reader::DataReaderFifo::new(fifo_reader_path);
    let mut writer = data_writer::DataWriterFifo::new(fifo_writer_path);
    let mut writer_csv = data_writer::DataWriterCsv::new(filename.to_string());
    let mut writer_csv_firsts = data_writer::DataWriterCsv::new(filename_firsts.to_string());
    let mut writer_csv_lasts = data_writer::DataWriterCsv::new(filename_lasts.to_string());

    let mut values = reader.inter_loop();

    let tol = 1.2;

    let mut firsts: Vec<f64> = Vec::new();
    let mut lasts: Vec<f64> = Vec::new();
    let mut last_point_valley: bool = true;
    let mut spike_marked: bool = true;
    let mut spike = -1.0;
    let mut first_new_iter: bool = true;
    let mut second_new_iter: bool = true;

    let mut t_act = 0.0;
    let mut x_act = 0.0;

    let mut t_next = 0.0;
    let mut x_next = 0.0;

    let mut dx;

    let mut prev_sign = 0.0;
    let mut dx_sign;

    // send like: writer.inter_loop(&vec![DataArgument::new("e".to_string(), new_e)]);
    loop {
        if let data_reader::DataReaderMessages::Values(vec_values) = values {
            for data_line in &vec_values {
                writer_csv.inter_loop(data_line);

                if first_new_iter {
                    if let Some(time_arg) = data_line.iter().find(|x| x.get_key().contains("time"))
                    {
                        t_act = time_arg.get_value();
                    }
                    if let Some(x_arg) = data_line.iter().find(|x| x.get_key().contains("x")) {
                        x_act = x_arg.get_value();
                    }

                    t_next = 0.0;
                    x_next = 0.0;

                    prev_sign = 0.0;

                    first_new_iter = false;
                    second_new_iter = false;
                } else {
                    if let Some(x_arg) = data_line.iter().find(|x| x.get_key().contains("x")) {
                        x_next = x_arg.get_value();
                    }
                    if let Some(t_arg) = data_line.iter().find(|x| x.get_key().contains("time")) {
                        t_next = t_arg.get_value();
                    }

                    dx = (x_next - x_act) / (t_next - t_act);

                    if second_new_iter {
                        prev_sign = dx.signum();
                        second_new_iter = false;
                    }

                    dx_sign = dx.signum();

                    if dx_sign != prev_sign && x_act <= tol
                    // here is identified the LAST spike (at the end of the Burst Duration)
                    {
                        if spike_marked {
                            lasts.push(spike);
                            spike_marked = false;
                        }

                        last_point_valley = true;
                    } else if dx_sign != prev_sign && last_point_valley {
                        firsts.push(t_act); //here is identified the FIRST spike (at the begining of the Burst Duration)
                        last_point_valley = false;
                    } else if dx_sign != prev_sign {
                        spike = t_act;
                        spike_marked = true;
                    }

                    prev_sign = dx_sign;
                    t_act = t_next;
                    x_act = x_next;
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
    // just for testing
    writer_csv_firsts.inter_loop(
        &firsts
            .iter()
            .map(|x| DataArgument::new("first".to_string(), *x))
            .collect::<Vec<DataArgument>>(),
    );
    writer_csv_firsts.after_loop();

    writer_csv_lasts.inter_loop(
        &lasts
            .iter()
            .map(|x| DataArgument::new("last".to_string(), *x))
            .collect::<Vec<DataArgument>>(),
    );
    writer_csv_lasts.after_loop();
}
