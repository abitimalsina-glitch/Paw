use std::env::args;

use std::fs;
use terminal_size::{terminal_size, Width};

const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";

fn read_file(file_name: &str) {
    match fs::read_to_string(file_name) {
    Ok(content) => {
        print_separator();
        println!("File Name: {BOLD}{file_name}{RESET}");
        print_separator();
        println!("{}", content);
        print_separator();
    }
    Err(e) => eprintln!("{RED}paw: cannot read '{file_name}': {e}{RESET}\n"),
    }
}

fn print_separator() {
    let Some((Width(width), _)) = terminal_size() else {
        return;
    };

    println!("{}", "─".repeat(width as usize));
}

fn main() {
    arguments();
}

fn arguments() {
    let arguments: Vec<String> = args().collect();

    if arguments.len() < 2 {
        eprintln!("Usage: paw <filename> [filename...]");
        return;
    }

    for argument in arguments.iter().skip(1) {
        read_file(argument.as_str());
    }
}
