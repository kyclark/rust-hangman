use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    match hangman::run(hangman::Args::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}
