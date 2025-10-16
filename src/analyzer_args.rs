use std::num::{ParseFloatError, ParseIntError};
use std::process;

pub struct AnalyzerArgs {
    pub filename: String,
    pub write_fifo_path: String,
    pub read_fifo_path: String,
    pub e_reduce: f64,
    pub max_e: f64,
    pub n_bursts: u32,
    pub std_dev_tol: f64,
    pub stop_with_std: bool,
    pub x_tol: f64,
}

impl AnalyzerArgs {
    pub fn print_help(&self) {
        const BOLD: &str = "\x1b[1m";
        const CYAN: &str = "\x1b[36m";
        const RESET: &str = "\x1b[0m";
        const GREEN: &str = "\x1b[32m";

        println!("\n{BOLD}{GREEN}Data Storing Options:{RESET}");

        println!(
            "\t{CYAN}{BOLD}-f, --filename{RESET}{CYAN}  <FILENAME>{RESET}\n\t\tFilename for storing data under `data/` directory (CSV only). Default `{}`",
            self.filename
        );

        println!("\n{BOLD}{GREEN}I/O Options:{RESET}");

        println!(
            "\t{CYAN}{BOLD}-wfp, --write-fifo-path{RESET}{CYAN}  <WRITE_FIFO_PATH>{RESET}\n\t\tFifo path for writing the analysis data. Default `{}`",
            self.write_fifo_path
        );
        println!(
            "\t{CYAN}{BOLD}-rfp, --read-fifo-path{RESET}{CYAN}  <READ_FIFO_PATH>{RESET}\n\t\tFifo path for reading the result of the interaction. Default `{}`",
            self.read_fifo_path
        );

        println!("\n{BOLD}{GREEN}Analysis Options:{RESET}");

        println!(
            "\t{CYAN}{BOLD}-erf, --e-reduce-factor{RESET}{CYAN}  <E_REDUCE_FACTOR>{RESET}\n\t\tNumber that will be substracted from e. Default `{}`",
            self.e_reduce
        );
        println!(
            "\t{CYAN}{BOLD}-me, --max-e{RESET}{CYAN}  <MAX_E>{RESET}\n\t\tMaximum value to e to reach. Default `{}`",
            self.max_e
        );
        println!(
            "\t{CYAN}{BOLD}-nob, --number-of-bursts{RESET}{CYAN}  <NUMBER_OF_BURSTS>{RESET}\n\t\tNumber of bursts observed before doing the analysis. Default `{}`",
            self.n_bursts
        );
        println!(
            "\t{CYAN}{BOLD}-sdt, --standard-deviation-tolerance{RESET}{CYAN}  <STANDARD_DEVIATION_TOLERANCE>{RESET}\n\t\tStandard deviation tolerance for the analyisis. Default `{}`",
            self.std_dev_tol
        );
        println!(
            "\t{CYAN}{BOLD}-swsd, --stop-with-standard-deviation{RESET}\n\t\tStops with standar deviation instead of maximum e. Default `{}`",
            self.stop_with_std
        );
        println!(
            "\t{CYAN}{BOLD}-xt, --x-tolerance{RESET}{CYAN}  <X_TOLERANCE>{RESET}\n\t\tThe tolerance of x parameter on the analysis. Default `{}`",
            self.x_tol
        );
    }

    fn parse_float_arg(
        &mut self,
        args: &[String],
        long_option: &str,
        short_option: &str,
    ) -> Result<Option<f64>, String> {
        let possible_arg = args
            .iter()
            .position(|x| x == long_option || x == short_option);

        if let Some(arg_index) = possible_arg {
            if arg_index + 1 == args.len() {
                return Err(format!("Need value after {}", args[arg_index]));
            }

            let possible_arg: Result<f64, ParseFloatError> = args[arg_index + 1].parse();

            match possible_arg {
                Err(e) => return Err(e.to_string()),
                Ok(parsed) => {
                    return Ok(Some(parsed));
                }
            };
        }

        Ok(None)
    }

    pub fn parse_args(&mut self, args: &[String]) -> Result<(), String> {
        let mut possibles: Vec<u32> = Vec::new();
        let possible_help = args.iter().position(|x| x == "--help" || x == "-h");

        if possible_help.is_some() {
            println!("Executes the Hindmarsh-Rose model analysis on e parameter.");
            self.print_help();
            process::exit(0);
        }

        let possible_filename = args.iter().position(|x| x == "--filename" || x == "-f");

        if let Some(filename_index) = possible_filename {
            possibles.push(2);
            if filename_index + 1 == args.len() {
                return Err(format!("Need value after {}", args[filename_index]));
            }

            let possible_filename = args[filename_index + 1].to_string();

            match possible_filename.contains(".csv") {
                true => self.filename = possible_filename,
                false => self.filename = possible_filename + ".csv",
            };
        }

        let possible_write_fifo_path = args
            .iter()
            .position(|x| x == "--write-fifo-path" || x == "-wfp");

        if let Some(write_fifo_path_index) = possible_write_fifo_path {
            possibles.push(2);

            if write_fifo_path_index + 1 == args.len() {
                return Err(format!("Need value after {}", args[write_fifo_path_index]));
            }

            let possible_write_fifo_path = args[write_fifo_path_index + 1].to_string();

            self.write_fifo_path = possible_write_fifo_path;
        }

        let possible_read_fifo_path = args
            .iter()
            .position(|x| x == "--read-fifo-path" || x == "-rfp");

        if let Some(read_fifo_path_index) = possible_read_fifo_path {
            possibles.push(2);

            if read_fifo_path_index + 1 == args.len() {
                return Err(format!("Need value after {}", args[read_fifo_path_index]));
            }

            let possible_read_fifo_path = args[read_fifo_path_index + 1].to_string();

            self.read_fifo_path = possible_read_fifo_path;
        }

        let possible_e_reduce = self.parse_float_arg(args, "--e-reduce-factor", "-erf");

        match possible_e_reduce {
            Err(e) => return Err(e.to_string()),
            Ok(parse_e_reduce) => {
                if let Some(e_reduce) = parse_e_reduce {
                    possibles.push(2);
                    self.e_reduce = e_reduce;
                }
            }
        };

        let possible_max_e = self.parse_float_arg(args, "--max-e", "-me");

        match possible_max_e {
            Err(e) => return Err(e.to_string()),
            Ok(parse_max_e) => {
                if let Some(max_e) = parse_max_e {
                    possibles.push(2);
                    self.max_e = max_e;
                }
            }
        };

        let possible_std_dev_tol =
            self.parse_float_arg(args, "--standard-deviation-tolerance", "-sdt");

        match possible_std_dev_tol {
            Err(e) => return Err(e.to_string()),
            Ok(parse_std_dev_tol) => {
                if let Some(std_dev_tol) = parse_std_dev_tol {
                    possibles.push(2);
                    self.std_dev_tol = std_dev_tol;
                }
            }
        };

        let possible_x_tol = self.parse_float_arg(args, "--x-tolerance", "-xt");

        match possible_x_tol {
            Err(e) => return Err(e.to_string()),
            Ok(parse_x_tol) => {
                if let Some(x_tol) = parse_x_tol {
                    possibles.push(2);
                    self.x_tol = x_tol;
                }
            }
        };

        // ------------ no floats --------------

        let possible_downsaple = args
            .iter()
            .position(|x| x == "--number-of-bursts" || x == "-nob");

        if let Some(n_bursts_index) = possible_downsaple {
            possibles.push(2);
            if n_bursts_index + 1 == args.len() {
                return Err(format!("Need value after {}", args[n_bursts_index]));
            }
            let possible_downsaple: Result<u32, ParseIntError> = args[n_bursts_index + 1].parse();

            match possible_downsaple {
                Err(e) => return Err(e.to_string()),
                Ok(parse_n_bursts_increment) => self.n_bursts = parse_n_bursts_increment,
            };
        }
        let possible_stop_with_std = args
            .iter()
            .position(|x| x == "--stop-with-standard-deviation" || x == "-swsd");

        if possible_stop_with_std.is_some() {
            possibles.push(1);
            self.stop_with_std = true;
        }

        if possibles.iter().sum::<u32>() as usize != args.len() {
            eprintln!("Hindmarsh-Rose Analyzer Program error: Error on arguments");
            self.print_help();
            process::exit(1);
        }

        Ok(())
    }
}
