use hindmarsh_rose_analyzer_rs::{analyzer_args::AnalyzerArgs, run};
use std::{env, process};

fn main() {
    let filename = "hindmarsh-rose-analysis.csv".to_string();
    let write_fifo_path = "/tmp/hindmarsh-rust-analyzer".to_string();
    let read_fifo_path = "/tmp/hindmarsh-rust-model".to_string();
    let e_reduce = 0.01;
    let max_e = 3.222;
    let n_bursts = 6;
    let stop_with_std = false;
    let std_dev_tol = 10.0;
    let x_tol = -1.2;

    let args: Vec<String> = env::args().collect();
    let mut analyzer_args = AnalyzerArgs {
        filename,
        write_fifo_path,
        read_fifo_path,
        e_reduce,
        max_e,
        n_bursts,
        std_dev_tol,
        stop_with_std,
        x_tol,
    };

    match analyzer_args.parse_args(&args[1..]) {
        Err(e) => {
            eprintln!("Hindmarsh-Rose Analyzer Program error: {e}");
            process::exit(1);
        }
        Ok(()) => run(analyzer_args),
    };
}
