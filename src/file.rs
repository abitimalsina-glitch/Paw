use crate::error::Error;
use crate::syntax::highlight_reader;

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

impl<R> LastByteReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            last_byte: None,
        }
    }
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

impl<R: BufRead> BufRead for LastByteReader<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        let buffer = self.inner.fill_buf()?;

        if let Some(&byte) = buffer.last() {
            self.last_byte = Some(byte);
        }

        Ok(buffer)
    }

    fn consume(&mut self, amount: usize) {
        self.inner.consume(amount);
    }
}

/// Adds line numbers while preserving the original line contents.
struct NumberingWriter<'a, W: Write> {
    inner: &'a mut W,
    line: Vec<u8>,
    line_number: usize,
    number_nonblank: bool,
    is_terminal: bool,
}

impl<'a, W: Write> NumberingWriter<'a, W> {
    fn new(
        inner: &'a mut W,
        number_nonblank: bool,
        is_terminal: bool,
    ) -> Self {
        Self {
            inner,
            line: Vec::new(),
            line_number: 1,
            number_nonblank,
            is_terminal,
        }
    }

    /// Writes one complete line with its optional line number.
    fn write_line(&mut self) -> io::Result<()> {
        let blank = is_blank(&self.line);

        if !self.number_nonblank || !blank {
            if self.is_terminal {
                write!(
                    self.inner,
                    "{GRAY}{}.{RESET}    ",
                    self.line_number
                )?;
            } else {
                write!(self.inner, "{}    ", self.line_number)?;
            }

            self.line_number += 1;
        }

        self.inner.write_all(&self.line)?;
        self.line.clear();

        Ok(())
    }

    /// Writes remaining content and adds a newline for terminal output.
    fn finish(&mut self) -> io::Result<()> {
        if !self.line.is_empty() {
            self.write_line()?;

            if self.is_terminal {
                writeln!(self.inner)?;
            }
        }

        self.inner.flush()
    }
}

impl<W: Write> Write for NumberingWriter<'_, W> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        for &byte in buffer {
            self.line.push(byte);

            if byte == b'\n' {
                self.write_line()?;
            }
        }

        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Reads and displays a file.
pub fn read_file(
    file_name: &str,
    show_line_numbers: bool,
    number_nonblank: bool,
    plain: bool,
) -> Result<(), Error> {
    let file = fs::File::open(file_name)
        .map_err(|error| Error::from_io(file_name, error))?;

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

    let mut output =
        BufWriter::with_capacity(64 * 1024, stdout.lock());

    let numbering = show_line_numbers || number_nonblank;

    if is_terminal {
        print_header(&mut output, file_name)?;
    }

    // Copy bytes directly when highlighting and numbering are unnecessary.
    if !numbering && (!is_terminal || plain) {
        let mut tracked = LastByteReader::new(&mut reader);

        io::copy(&mut tracked, &mut output)
            .map_err(|error| Error::from_io(source, error))?;

        if is_terminal
            && tracked.last_byte.is_some()
            && tracked.last_byte != Some(b'\n')
        {
            writeln!(output)
                .map_err(|error| Error::from_io("stdout", error))?;
        }

        if is_terminal && file_name.is_some() {
            print_separator(&mut output)?;
        }

        return output
            .flush()
            .map_err(|error| Error::from_io("stdout", error));
    }

    // Highlight terminal output unless plain mode is enabled.
    if is_terminal && !plain {
        if numbering {
            let mut numbered_output = NumberingWriter::new(
                &mut output,
                number_nonblank,
                is_terminal,
            );

            highlight_reader(
                &mut reader,
                &mut numbered_output,
                file_name.unwrap_or(""),
            )
                .map_err(|error| Error::from_io(source, error))?;

            numbered_output
                .finish()
                .map_err(|error| Error::from_io("stdout", error))?;
        } else {
            let mut tracked = LastByteReader::new(&mut reader);

            highlight_reader(
                &mut tracked,
                &mut output,
                file_name.unwrap_or(""),
            )
                .map_err(|error| Error::from_io(source, error))?;

            if tracked.last_byte.is_some()
                && tracked.last_byte != Some(b'\n')
            {
                writeln!(output)
                    .map_err(|error| Error::from_io("stdout", error))?;
            }
        }
    } else {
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

    output
        .flush()
        .map_err(|error| Error::from_io("stdout", error))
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
    let mut last_byte: Option<u8> = None;

    loop {
        line.clear();

        let bytes_read = reader
            .read_until(b'\n', &mut line)
            .map_err(|error| Error::from_io(source, error))?;

        if bytes_read == 0 {
            break;
        }

        last_byte = line.last().copied();

        let blank = is_blank(&line);

        if numbering && !(number_nonblank && blank) {
            if is_terminal {
                write!(
                    output,
                    "{GRAY}{line_number}.{RESET}    "
                )
                    .map_err(|error| Error::from_io("stdout", error))?;
            } else {
                write!(output, "{line_number}    ")
                    .map_err(|error| Error::from_io("stdout", error))?;
            }

            line_number += 1;
        }

        output
            .write_all(&line)
            .map_err(|error| Error::from_io("stdout", error))?;
    }

    if is_terminal
        && last_byte.is_some()
        && last_byte != Some(b'\n')
    {
        writeln!(output)
            .map_err(|error| Error::from_io("stdout", error))?;
    }

    Ok(())
}

/// Returns true if a line contains only ASCII whitespace.
fn is_blank(line: &[u8]) -> bool {
    line.iter().all(u8::is_ascii_whitespace)
}

/// Prints the filename header.
fn print_header(
    output: &mut impl Write,
    file_name: Option<&str>,
) -> Result<(), Error> {
    if let Some(file_name) = file_name {
        print_separator(output)?;

        writeln!(
            output,
            "File Name: {BOLD}{file_name}{RESET}"
        )
            .map_err(|error| Error::from_io("stdout", error))?;

        print_separator(output)?;
    }

    Ok(())
}

/// Prints a horizontal separator matching the terminal width.
fn print_separator(output: &mut impl Write) -> Result<(), Error> {
    let Some((Width(width), _)) = terminal_size() else {
        return Ok(());
    };

    writeln!(output, "{}", "─".repeat(width as usize))
        .map_err(|error| Error::from_io("stdout", error))
}