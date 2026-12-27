use crate::error::Error;
use crate::syntax::highlight_content;
use std::fs;
use std::io::{self, IsTerminal, Read};
use terminal_size::{Width, terminal_size};

// ANSI escape sequences used for terminal output formatting.
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const GRAY: &str = "\x1b[38;5;245m";

/// Reads and displays a file.
pub fn read_file(
    file_name: &str,
    show_line_numbers: bool,
    plain: bool,
) -> Result<(), Error> {
    let content = fs::read_to_string(file_name)
        .map_err(|error| Error::from_io(file_name, error))?;

    print_content(&content, Some(file_name), show_line_numbers, plain);

    Ok(())
}

/// Reads and displays content from stdin.
pub fn read_stdin(
    show_line_numbers: bool,
    plain: bool,
) -> Result<(), Error> {
    let mut content = String::new();

    io::stdin()
        .read_to_string(&mut content)
        .map_err(|error| Error::from_io("stdin", error))?;

    print_content(&content, None, show_line_numbers, plain);

    Ok(())
}

/// Displays content with optional decorations and syntax highlighting.
fn print_content(
    content: &str,
    file_name: Option<&str>,
    show_line_numbers: bool,
    plain: bool,
) {
    let stdout_is_terminal = io::stdout().is_terminal();

    // Apply syntax highlighting only when appropriate.
    let highlighted;
    let output = if plain || !stdout_is_terminal {
        content
    } else {
        highlighted = highlight_content(content, file_name.unwrap_or(""));
        &highlighted
    };

    // Display decorations only in an interactive terminal.
    if stdout_is_terminal {
        if let Some(file_name) = file_name {
            print_separator();
            println!("File Name: {BOLD}{file_name}{RESET}");
            print_separator();
        }
    }

    // Display contents with optional line numbering.
    if show_line_numbers {
        for (index, line) in output.lines().enumerate() {
            if stdout_is_terminal {
                println!("{GRAY}{}.{RESET}    {line}", index + 1);
            } else {
                println!("{line}");
            }
        }
    } else {
        print!("{output}");

        if !content.ends_with('\n') {
            println!();
        }
    }

    // Display closing decoration.
    if stdout_is_terminal && file_name.is_some() {
        print_separator();
    }
}

/// Prints a horizontal separator matching the terminal width.
fn print_separator() {
    let Some((Width(width), _)) = terminal_size() else {
        return;
    };

    println!("{}", "─".repeat(width as usize));
}