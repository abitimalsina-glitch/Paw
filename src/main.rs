mod cli;
mod file;
mod syntax;

use clap::Parser;
use cli::Cli;
use file::read_file;

fn main() {
    let cli = Cli::parse();

    let mut failed = false;

    for file_name in cli.files {
        if !read_file(&file_name, cli.number, cli.plain) {
            failed = true;
        }
    }

    if failed {
        std::process::exit(1);
    }
}
