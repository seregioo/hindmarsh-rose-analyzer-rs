use hindmarsh_rose_analyzer_rs::{analyzer_args::AnalyzerArgs, run};
use std::{env, process};

fn main() {
    let filename = "hindmarsh-rose.csv".to_string();
    let read_fifo_path = "/tmp/hindmarsh_rose_fifo".to_string();
    let write_fifo_path = "/tmp/hindmarsh_rose_analyzer_fifo".to_string();
    let e_reduce = 0.01;
    let n_bursts = 6;
    let std_dev_tol = 10.0;
    let x_tol = -1.2;

    let args: Vec<String> = env::args().collect();
    let analyzer_args = AnalyzerArgs {
        filename,
        write_fifo_path,
        read_fifo_path,
        e_reduce,
        n_bursts,
        std_dev_tol,
        x_tol,
    };

    let parse_result = analyzer_args.parse_args(args);
    match parse_result {
        Err(e) => {
            eprintln!("Hindmarsh-Rose Analyzer Program error: {e}");
            process::exit(1);
        }
        Ok(parsed_args) => run(parsed_args),
    };
}
