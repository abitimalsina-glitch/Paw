mod cli;
mod error;
mod file;
mod syntax;

use clap::Parser;
use cli::Cli;
use file::{read_file, read_stdin};
use std::io::IsTerminal;
use std::process::ExitCode;

const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut failed = false;

    // Read from stdin when no files are provided and stdin is piped.
    if cli.files.is_empty() && !std::io::stdin().is_terminal() {
        if let Err(error) = read_stdin(cli.number, cli.number_nonblank, cli.plain) {
            eprintln!("{RED}paw: {error}{RESET}");
            failed = true;
        }
    } else {
        // Process each file independently and continue after errors.
        for file_name in &cli.files {
            match read_file(
                file_name,
                cli.number,
                cli.number_nonblank,
                cli.plain,
            ) {
                Ok(()) => {}

                Err(error) => {
                    eprintln!("{RED}paw: {error}{RESET}");
                    failed = true;
                }
            }
        }
    }

    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}