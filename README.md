# paw 🐾

**A lightweight command-line file viewer written in Rust.**

Inspired by Unix `cat` and `bat`.

[![Crates.io](https://img.shields.io/crates/v/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![Downloads](https://img.shields.io/crates/d/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## Overview

`paw` is a lightweight terminal utility for reading and displaying file contents.

It supports multiple files, syntax highlighting, optional line numbering, terminal-aware output formatting, and readable error messages.

With adaptive Catppuccin themes, `paw` automatically selects a suitable syntax highlighting theme based on your terminal's background.

## Features

- **Syntax highlighting:** Highlight source code using Syntect.
- **Adaptive themes:** Automatically select Catppuccin Mocha or Catppuccin Latte based on terminal appearance.
- **Multiple file support:** Read multiple files in a single invocation.
- **Line numbering:** Display line numbers using `-n` or `--number`.
- **File headers:** Clearly identify each file in the output.
- **Terminal-aware separators:** Adjust separator width to the terminal size.
- **Colored output:** Distinguish file headers, line numbers, syntax, and errors.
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

## Syntax Highlighting

`paw` uses Syntect to provide syntax highlighting for supported programming languages.

The language is detected using the file extension.

### Adaptive Themes

`paw` uses Catppuccin themes and automatically detects the terminal's appearance.

| Terminal appearance | Theme |
|---|---|
| Dark | Catppuccin Mocha |
| Light | Catppuccin Latte |
| Detection unavailable | Catppuccin Mocha |

The terminal's original background is preserved. `paw` only applies foreground syntax colors.

## Pipeline Usage

`paw` can send its output to other Unix command-line utilities.

### Display the first 20 lines

```bash
paw src/main.rs | head -20
```

### Count output lines

```bash
paw src/main.rs | wc -l
```

### Search file contents

```bash
paw src/main.rs | grep "fn main"
```

### Combine commands

```bash
paw src/main.rs | head -20 | wc -l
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
- Applies syntax highlighting to supported file types.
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

`paw` uses the following Rust crates:

- [Clap](https://crates.io/crates/clap) - Command-line argument parsing.
- [terminal_size](https://crates.io/crates/terminal_size) - Terminal dimension detection.
- [Syntect](https://crates.io/crates/syntect) - Syntax highlighting.
- [two-face](https://crates.io/crates/two-face) - Additional syntax definitions and embedded themes.
- [terminal-colorsaurus](https://crates.io/crates/terminal-colorsaurus) - Terminal color scheme detection.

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