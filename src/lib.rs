pub mod analyzer_args;
pub mod statistics;
use model_data_io::{
    DataArgument,
    data_reader::{self, DataReader},
    data_writer::{self, DataWriter},
};

const ROUND_E: u32 = 6;

fn round_to(value: f64, decimals: u32) -> f64 {
    let factor = 10_f64.powi(decimals as i32);
    (value * factor).round() / factor
}

pub fn run(parsed_args: analyzer_args::AnalyzerArgs) {
    let mut writer = data_writer::DataWriterFifo::new(parsed_args.write_fifo_path, false);
    let mut reader = data_reader::DataReaderFifo::new(parsed_args.read_fifo_path);
    let mut writer_csv = data_writer::DataWriterCsv::new(parsed_args.filename.to_string());
    let mut writer_csv_stds = data_writer::DataWriterCsv::new(
        parsed_args
            .filename
            .to_string()
            .replace(".csv", "-stds.csv"),
    );
    let mut writer_csv_intrabursts = data_writer::DataWriterCsv::new(
        parsed_args
            .filename
            .to_string()
            .replace(".csv", "-intrabursts.csv"),
    );

    let mut firsts: Vec<f64> = Vec::new();
    let mut lasts: Vec<f64> = Vec::new();

    let mut last_point_valley: bool = true;
    let mut spike_marked: bool = true;
    let mut first_new_iter: bool = true;
    let mut second_new_iter: bool = true;

    let mut spike = -1.0;

    let mut t_act = 0.0;
    let mut x_act = 0.0;

    let mut t_next = 0.0;
    let mut x_next = 0.0;

    let mut dx;

    let mut prev_sign = 0.0;
    let mut dx_sign;

    let mut new_e = 0.0;

    loop {
        let values = reader.inter_loop();
        if data_reader::DataReaderMessages::EndOfFile == values {
            break;
        }
        if let data_reader::DataReaderMessages::Values(vec_values) = values {
            for data_line in &vec_values {
                writer_csv.inter_loop(data_line);

                if first_new_iter {
                    if let Some(time_arg) = data_line.iter().find(|x| x.get_key() == "time") {
                        t_act = time_arg.get_value();
                    }
                    if let Some(x_arg) = data_line.iter().find(|x| x.get_key() == "x") {
                        x_act = x_arg.get_value();
                    }

                    t_next = 0.0;
                    x_next = 0.0;

                    prev_sign = 0.0;

                    first_new_iter = false;
                    second_new_iter = true;
                } else {
                    if let Some(x_arg) = data_line.iter().find(|x| x.get_key() == "x") {
                        x_next = x_arg.get_value();
                    }
                    if let Some(t_arg) = data_line.iter().find(|x| x.get_key() == "time") {
                        t_next = t_arg.get_value();
                    }

                    dx = (x_next - x_act) / (t_next - t_act);

                    if second_new_iter {
                        prev_sign = dx.signum();
                        if prev_sign == 0.0 {
                            prev_sign = 1.0
                        }
                        second_new_iter = false;
                    }

                    dx_sign = dx.signum();
                    if dx_sign == 0.0 {
                        dx_sign = 1.0
                    }

                    if dx_sign != prev_sign && x_act <= parsed_args.x_tol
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
            let possible_val_last = vec_values.iter().last();
            if let Some(val_last) = possible_val_last
                && firsts.len() >= parsed_args.n_bursts as usize
                && lasts.len() >= parsed_args.n_bursts as usize
            {
                while !firsts.is_empty() && !lasts.is_empty() && lasts[0] < firsts[0] {
                    lasts.remove(0);
                }

                let all_intra_bursts: Vec<f64> = firsts
                    .iter()
                    .zip(lasts.iter())
                    .map(|(&f, &l)| l - f)
                    .collect();
                let std_dev = statistics::std_dev(&all_intra_bursts);

                if std_dev > parsed_args.std_dev_tol || !parsed_args.stop_with_std {
                    let e_arg: Option<&DataArgument> = val_last.iter().find(|x| x.get_key() == "e");
                    if let Some(old_e) = e_arg {
                        new_e = old_e.get_value() - parsed_args.e_reduce;
                        if !parsed_args.stop_with_std
                            && round_to(new_e, ROUND_E) < round_to(parsed_args.max_e, ROUND_E)
                        {
                            break;
                        }
                        last_point_valley = true;
                        spike_marked = true;
                        spike = -1.0;
                        first_new_iter = true;
                        second_new_iter = true;
                        writer.inter_loop(&vec![DataArgument::new("e".to_string(), new_e)]);
                        writer_csv_stds.inter_loop(&vec![
                            DataArgument::new("e".to_string(), new_e),
                            DataArgument::new("std".to_string(), std_dev),
                        ]);

                        let mut lasts_m = lasts.clone();
                        let mut firsts_m = firsts.clone();
                        firsts_m.append(&mut lasts_m);
                        firsts_m.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        writer_csv_intrabursts.inter_loop(
                            &firsts_m
                                .iter()
                                .map(|x| DataArgument::new("time".to_string(), *x))
                                .collect::<Vec<DataArgument>>(),
                        );
                        firsts.clear();
                        lasts.clear();
                    }
                } else if parsed_args.stop_with_std {
                    break;
                }
            }
        }
    }
    println!("e converged to: {:.5}", new_e);

    writer.after_loop();
    writer_csv.after_loop();
    writer_csv_stds.after_loop();
    writer_csv_intrabursts.after_loop();
    reader.after_loop();
}
