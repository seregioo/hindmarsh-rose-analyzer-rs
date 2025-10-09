# Hindmarsh Rose Analyzer Rust

A program that analyze, communicating via pipes, the Hindmarsh Rose Model.


## Usage

Run the following command to see the different arguments and its defaults:
```bash
cargo run --stable -- -h
```

You will need to execute also a Hindmarsh Rose Model that uses `model-data-io` create (or at least one that writes on a pipe something with the format `{x:x_value,time:time_value,e:e_value}`), or you won't be able to communicate with it.
