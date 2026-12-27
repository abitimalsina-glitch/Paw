mod cli;
mod file;
mod syntax;
mod error;

use clap::Parser;
use cli::Cli;
use file::read_file;

const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

use std::process::ExitCode;

fn main() -> ExitCode {
    // Parse command-line arguments and options.
    let cli = Cli::parse();

    // Track whether any file operation fails.
    let mut failed = false;

    // Process each input file independently.
    for file_name in cli.files {
        match read_file(&file_name, cli.number, cli.plain) {
            Ok(()) => {}

            Err(error) => {
                eprintln!("{RED}paw: {error}{RESET}");
                failed = true;
            }
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}