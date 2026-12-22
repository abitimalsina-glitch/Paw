mod cli;
mod file;
mod syntax; 

use clap::Parser;
use cli::Cli; //Importing "Cli" struct from cli.rs
use file::read_file; // Imports "read_file" function from file.rs

fn main() {
    let cli = Cli::parse();

    for file_name in cli.files {
        read_file(&file_name, cli.number);
    }
}
