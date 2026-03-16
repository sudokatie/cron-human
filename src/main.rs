// Allow dead code - many items are library exports not used by the binary
#![allow(dead_code)]

use clap::Parser;
use std::process::ExitCode;

mod cli;
mod config;
mod cron;
mod english;
mod error;
mod natural;
mod output;

fn main() -> ExitCode {
    let args = cli::args::Args::parse();

    match cli::run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {}", e);
            match e {
                error::CronHumanError::InvalidCronSyntax { .. }
                | error::CronHumanError::InvalidRange { .. }
                | error::CronHumanError::InvalidFieldCount { .. } => ExitCode::from(1),
                error::CronHumanError::UnparseableInput { .. } => ExitCode::from(2),
                _ => ExitCode::from(3),
            }
        }
    }
}
