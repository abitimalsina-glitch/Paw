mod cli;
mod file;
mod syntax;

use clap::Parser;
use cli::Cli;
use file::read_file;

fn main() {
    // Parse command-line arguments and options.
    let cli = Cli::parse();

    // Track whether any file operation fails.
    let mut failed = false;

    // Process each input file independently.
    for file_name in cli.files {
        if !read_file(&file_name, cli.number, cli.plain) {
            failed = true;
        }
    }

    // Return a non-zero exit status if any operation failed.
    if failed {
        std::process::exit(1);
    }
}
