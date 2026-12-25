use crate::syntax::highlight_content;
use std::fs;
use terminal_size::{Width, terminal_size};

// ANSI escape sequences used for terminal output formatting.
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";
const GRAY: &str = "\x1b[38;5;245m";

/// Reads and displays a file with optional syntax highlighting and line numbering.
///
/// Returns `true` if the file is read and displayed successfully,
/// or `false` if the file cannot be read.
pub fn read_file(file_name: &str, show_line_numbers: bool, plain: bool) -> bool {
    // Read the file contents into a UTF-8 string.
    match fs::read_to_string(file_name) {
        Ok(content) => {
            // Separate the file header from its contents.
            print_separator();

            // Display the name of the file being processed.
            println!("File Name: {BOLD}{file_name}{RESET}");

            print_separator();

            // Apply syntax highlighting unless plain output is requested.
            let highlighted;
            let output = if plain {
                &content
            } else {
                highlighted = highlight_content(&content, file_name);
                &highlighted
            };

            // Display the contents with optional line numbering.
            if show_line_numbers {
                for (index, line) in output.lines().enumerate() {
                    println!("{GRAY}{}{RESET} {line}", index + 1);
                }
            } else {
                print!("{output}");

                // Preserve a clean terminal layout when the file
                // does not end with a newline character.
                if !content.ends_with('\n') {
                    println!();
                }
            }

            // Mark the end of the current file's output.
            print_separator();

            true
        }

        // Report read failures to stderr without interrupting
        // the processing of subsequent files.
        Err(error) => {
            eprintln!("{RED}paw: cannot read '{file_name}': {error}{RESET}");
            false
        }
    }
}

/// Prints a horizontal separator matching the terminal width.
///
/// Does nothing when the terminal dimensions cannot be determined.
fn print_separator() {
    let Some((Width(width), _)) = terminal_size() else {
        return;
    };

    println!("{}", "─".repeat(width as usize));
}