use std::{env, error::Error, fs, process};
use minigrep::Config;
fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|error|{
        eprintln!("Error: {error}");
        process::exit(1);
    });
    if let Err(e) = minigrep::run(config){

    }
}