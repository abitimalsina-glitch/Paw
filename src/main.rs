use std::env::args;
use std::fs;
use terminal_size::{Width, terminal_size};

const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";
const GRAY: &str = "\x1b[38;5;245m";

fn read_file(file_name: &str, show_line_numbers: bool) {
    match fs::read_to_string(file_name) {
        Ok(content) => {
            print_separator();
            println!("File Name: {BOLD}{file_name}{RESET}");
            print_separator();

            if show_line_numbers {
                let mut number = 1;

                for line in content.lines() {
                    println!("{GRAY}{number}.{RESET} {line}");
                    number += 1;
                }
            } else {
                println!("{}", content);
            }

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
        eprintln!("{RED}Usage: paw [-N] <filename> [filename...]{RESET}");
        return;
    }

    let show_line_numbers = arguments
        .iter()
        .any(|argument| argument == "-N" || argument == "-n");

    for argument in arguments.iter().skip(1) {
        if argument == "-N" || argument == "-n" {
            continue;
        }

        read_file(argument.as_str(), show_line_numbers);
    }
}
