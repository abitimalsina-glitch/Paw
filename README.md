# paw 🐾

**A lightweight command-line file viewer written in Rust.**

Inspired by Unix `cat` and `bat`.

[![Crates.io](https://img.shields.io/crates/v/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![Downloads](https://img.shields.io/crates/d/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## Overview

`paw` is a simple terminal utility for reading and displaying file contents.

It supports multiple files, optional line numbering, terminal-aware output formatting, and readable error messages.

Designed to be lightweight and straightforward, `paw` provides a convenient way to inspect files directly from your command line.

## Features

- **Multiple file support:** Read multiple files in a single invocation.
- **Line numbering:** Display line numbers using `-n` or `--number`.
- **File headers:** Clearly identify each file in the output.
- **Terminal-aware separators:** Adjust separator width to the terminal size.
- **Colored output:** Distinguish file headers, line numbers, and errors.
- **Error handling:** Continue processing remaining files when a file cannot be read.
- **Flexible paths:** Read files using relative or absolute paths.

## Installation

Install `paw` using Cargo:

```bash
cargo install paw-cli
```

This installs the `paw` executable.

**Requirements:**
- Rust
- Cargo

## Usage

The general command syntax is:

```bash
paw [OPTIONS] [FILES]...
```

### Display a file

```bash
paw hello.txt
```

### Display multiple files

```bash
paw hello.txt world.txt
```

### Display line numbers

```bash
paw -n hello.txt
```

Alternatively:

```bash
paw --number hello.txt
```

### Combine options with multiple files

```bash
paw -n hello.txt world.txt
```

### Read files from different directories

```bash
paw documents/notes.txt projects/readme.md
```

### View available options

```bash
paw --help
```

### Display the installed version

```bash
paw --version
```

## Command Reference

| Option | Description |
|---|---|
| `-n` | Display line numbers |
| `--number` | Display line numbers |
| `-h`, `--help` | Display help information |
| `-V`, `--version` | Display version information |

**Arguments:** One or more file paths can be supplied.

## Output Behavior

`paw` formats its output to make reading multiple files easier.

- Displays the filename before its contents.
- Uses separators to distinguish file output.
- Adjusts separator width based on terminal dimensions.
- Displays file-reading errors separately from regular output.
- Continues processing other files if one file cannot be read.

## Building from Source

Clone the repository:

```bash
git clone https://github.com/abitimalsina-glitch/Paw.git
```

Navigate into the project directory:

```bash
cd Paw
```

Build the project:

```bash
cargo build
```

For an optimized release build:

```bash
cargo build --release
```

The release executable will be generated at:

```text
target/release/paw
```

## Development

Format the source code:

```bash
cargo fmt
```

Run the test suite:

```bash
cargo test
```

Check the project for common mistakes and potential improvements:

```bash
cargo clippy
```

## Dependencies

`paw` uses a small set of dependencies:

- [Clap](https://crates.io/crates/clap) - Command-line argument parsing.
- [terminal_size](https://crates.io/crates/terminal_size) - Terminal dimension detection.

## Contributing

Contributions, bug reports, and suggestions are welcome.

1. Fork the repository.
2. Create a new branch for your changes.
3. Make your changes.
4. Run the formatter and tests.
5. Submit a pull request.

For larger changes, consider opening an issue first to discuss the proposed changes.

## License

Distributed under the MIT License. See [LICENSE](LICENSE) for more information.

---

Built with Rust 🦀
