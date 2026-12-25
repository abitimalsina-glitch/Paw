use std::fs;
use terminal_size::{Width, terminal_size};
use crate::syntax::highlight_content;

const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";
const GRAY: &str = "\x1b[38;5;245m";

pub fn read_file(
    file_name: &str,
    show_line_numbers: bool,
    plain: bool,
) -> bool {
    match fs::read_to_string(file_name) {
        Ok(content) => {
            print_separator();

            println!("File Name: {BOLD}{file_name}{RESET}");

            print_separator();

            let highlighted;
            let output = if plain {
                &content
            } else {
                highlighted = highlight_content(&content, file_name);
                &highlighted
            };

            if show_line_numbers {
                for (index, line) in output.lines().enumerate() {
                    println!("{GRAY}{}{RESET} {line}", index + 1);
                }
            } else {
                print!("{output}");

                if !content.ends_with('\n') {
                    println!();
                }
            }

            print_separator();

            true
        }

        Err(error) => {
            eprintln!("{RED}paw: cannot read '{file_name}': {error}{RESET}");
            false
        }
    }
}

fn print_separator() {
    let Some((Width(width), _)) = terminal_size() else {
        return;
    };

    println!("{}", "─".repeat(width as usize));
}
