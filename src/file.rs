
use crate::error::Error;
use crate::syntax::highlight_content;
use std::fs;
use terminal_size::{Width, terminal_size};

// ANSI escape sequences used for terminal output formatting.
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const GRAY: &str = "\x1b[38;5;245m";

/// Reads and displays a file with optional syntax highlighting and line numbering.
///
/// Returns `Ok(())` when successful, or an `Error` when reading fails.
pub fn read_file(file_name: &str, show_line_numbers: bool, plain: bool, ) -> Result<(), Error> {
    let content = fs::read_to_string(file_name)
        .map_err(|error| Error::from_io(file_name, error))?;

    // Display the file header.
    print_separator();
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
            println!("{GRAY}{}.{RESET} {line}", index + 1);
        }
    } else {
        print!("{output}");

        if !content.ends_with('\n') {
            println!();
        }
    }

    // Mark the end of the file.
    print_separator();

    Ok(())
}

/// Prints a horizontal separator matching the terminal width.
fn print_separator() {
    let Some((Width(width), _)) = terminal_size() else {
        return;
    };

    println!("{}", "─".repeat(width as usize));
}
