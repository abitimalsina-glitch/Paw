use crate::error::Error;
use crate::syntax::highlight_content;
use std::fs;
use std::io::{self, BufRead, BufReader, BufWriter, IsTerminal, Read, Write};
use terminal_size::{Width, terminal_size};

const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const GRAY: &str = "\x1b[38;5;245m";

/// Tracks the last byte read from an input stream.
struct LastByteReader<R> {
    inner: R,
    last_byte: Option<u8>,
}

impl<R: Read> Read for LastByteReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let bytes_read = self.inner.read(buffer)?;

        if bytes_read > 0 {
            self.last_byte = Some(buffer[bytes_read - 1]);
        }

        Ok(bytes_read)
    }
}

/// Reads and displays a file.
pub fn read_file(
    file_name: &str,
    show_line_numbers: bool,
    number_nonblank: bool,
    plain: bool,
) -> Result<(), Error> {
    let file = fs::File::open(file_name).map_err(|error| Error::from_io(file_name, error))?;

    display_content(
        BufReader::new(file),
        Some(file_name),
        show_line_numbers,
        number_nonblank,
        plain,
    )
}

/// Reads and displays content from stdin.
pub fn read_stdin(
    show_line_numbers: bool,
    number_nonblank: bool,
    plain: bool,
) -> Result<(), Error> {
    display_content(
        io::stdin().lock(),
        None,
        show_line_numbers,
        number_nonblank,
        plain,
    )
}

/// Displays content using buffered input and output.
fn display_content<R: BufRead>(
    mut reader: R,
    file_name: Option<&str>,
    show_line_numbers: bool,
    number_nonblank: bool,
    plain: bool,
) -> Result<(), Error> {
    let source = file_name.unwrap_or("stdin");
    let stdout = io::stdout();
    let is_terminal = stdout.is_terminal();
    let mut output = BufWriter::new(stdout.lock());

    let numbering = show_line_numbers || number_nonblank;

    // Copy bytes directly when formatting and numbering are unnecessary.
    if !numbering && (!is_terminal || plain) {
        
        let mut tracked = LastByteReader {
            inner: reader,
            last_byte: None,
        };

        io::copy(&mut tracked, &mut output).map_err(|error| Error::from_io(source, error))?;

        if tracked.last_byte != Some(b'\n') {
            writeln!(output).map_err(write_error)?;
        }

        return output.flush().map_err(write_error);
    }

    if is_terminal && !plain {
        let mut bytes = Vec::new();

        reader
            .read_to_end(&mut bytes)
            .map_err(|error| Error::from_io(source, error))?;

        let content = match std::str::from_utf8(&bytes) {
            Ok(text) => highlight_content(text, file_name.unwrap_or("")).into_bytes(),
            Err(_) => bytes,
        };

        print_header(&mut output, file_name)?;

        write_body(
            &mut content.as_slice(),
            &mut output,
            source,
            numbering,
            number_nonblank,
            is_terminal,
        )?;
    } else {
        if is_terminal {
            print_header(&mut output, file_name)?;
        }

        write_body(
            &mut reader,
            &mut output,
            source,
            numbering,
            number_nonblank,
            is_terminal,
        )?;
    }

    if is_terminal && file_name.is_some() {
        print_separator(&mut output)?;
    }

    output.flush().map_err(write_error)
}

/// Writes content and optionally numbers its lines.
fn write_body(
    reader: &mut impl BufRead,
    output: &mut impl Write,
    source: &str,
    numbering: bool,
    number_nonblank: bool,
    is_terminal: bool,
) -> Result<(), Error> {
    let mut line = Vec::new();
    let mut line_number: usize = 1;
    let mut ends_with_newline = false;

    loop {
        line.clear();

        let bytes_read = reader
            .read_until(b'\n', &mut line)
            .map_err(|error| Error::from_io(source, error))?;

        if bytes_read == 0 {
            break;
        }

        ends_with_newline = line.ends_with(b"\n");

        let blank = is_blank(&line);

        if numbering && !(number_nonblank && blank) {
            if is_terminal {
                write!(output, "{GRAY}{line_number}.{RESET}    ").map_err(write_error)?;
            } else {
                write!(output, "{line_number}    ").map_err(write_error)?;
            }

            line_number += 1;
        }

        output.write_all(&line).map_err(write_error)?;
    }

    if !ends_with_newline {
        writeln!(output).map_err(write_error)?;
    }

    Ok(())
}

/// Returns true if a line contains only whitespace and ANSI color codes.
fn is_blank(line: &[u8]) -> bool {
    let mut bytes = line.iter();

    while let Some(&byte) = bytes.next() {
        if byte == 0x1b {
            bytes.find(|&&next| next == b'm');
        } else if !byte.is_ascii_whitespace() {
            return false;
        }
    }

    true
}

/// Prints the filename header.
fn print_header(output: &mut impl Write, file_name: Option<&str>) -> Result<(), Error> {
    if let Some(file_name) = file_name {
        print_separator(output)?;

        writeln!(output, "File Name: {BOLD}{file_name}{RESET}").map_err(write_error)?;

        print_separator(output)?;
    }

    Ok(())
}

/// Prints a horizontal separator matching the terminal width.
fn print_separator(output: &mut impl Write) -> Result<(), Error> {
    let Some((Width(width), _)) = terminal_size() else {
        return Ok(());
    };

    writeln!(output, "{}", "─".repeat(width as usize)).map_err(write_error)
}

/// Wraps a failure to write to stdout.
fn write_error(error: io::Error) -> Error {
    Error::from_io("stdout", error)
}
