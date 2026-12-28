# Paw 🐾

**A lightweight command-line file viewer written in Rust.**

Inspired by Unix `cat` and [`bat`](https://github.com/sharkdp/bat).

[![Crates.io](https://img.shields.io/crates/v/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![Downloads](https://img.shields.io/crates/d/paw-cli.svg)](https://crates.io/crates/paw-cli)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## Overview

`paw` is a lightweight terminal utility for reading and displaying file contents.

It supports multiple files, syntax highlighting, line numbering, plain output, standard input, and Unix pipelines.

With adaptive Catppuccin themes, Paw automatically selects a suitable syntax highlighting theme based on your terminal's background.

Paw also detects whether standard output is connected to a terminal. It automatically disables terminal decorations and syntax highlighting when output is redirected or piped, keeping command-line workflows clean.

## Features

- **Syntax highlighting:** Highlight source code using Syntect.
- **Adaptive themes:** Automatically select Catppuccin Mocha or Catppuccin Latte based on terminal appearance.
- **Multiple files:** Read multiple files in a single invocation.
- **Standard input:** Read content from stdin, including Unix pipelines.
- **Line numbering:** Display line numbers using `-n` or `--number`.
- **Non-blank numbering:** Number only non-empty lines using `-b` or `--number-nonblank`.
- **Plain output:** Disable syntax highlighting using `-p` or `--plain`.
- **Combined options:** Combine short flags, such as `-np`.
- **File headers:** Clearly identify files in terminal output.
- **Terminal-aware formatting:** Detect terminal output and adjust formatting accordingly.
- **Dynamic separators:** Adjust separator width to terminal dimensions.
- **Colored output:** Distinguish headers, line numbers, syntax, and errors.
- **Error handling:** Continue processing remaining files when a file cannot be read.
- **Exit codes:** Return a non-zero exit status when one or more files cannot be read.
- **Flexible paths:** Support relative and absolute file paths.

## Installation

Install Paw using Cargo:

```bash
cargo install paw-cli
```

This installs the `paw` executable.

**Requirements:**
- Rust
- Cargo

## Usage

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

### Number non-empty lines

```bash
paw -b hello.txt
```

Alternatively:

```bash
paw --number-nonblank hello.txt
```

Unlike `-n`, this option skips blank lines when assigning line numbers.

### Disable syntax highlighting

```bash
paw -p hello.txt
```

Alternatively:

```bash
paw --plain hello.txt
```

### Combine options

Short options can be combined:

```bash
paw -np hello.txt
```

This displays line numbers without syntax highlighting.

You can also specify options separately:

```bash
paw -n -p hello.txt
```

### Read files from different directories

```bash
paw documents/notes.txt projects/readme.md
```

### Read from standard input

Paw can read content directly from stdin.

```bash
cat hello.txt | paw
```

You can also pipe output from another command:

```bash
echo "Hello, Paw!" | paw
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

Paw uses Syntect to provide syntax highlighting for supported programming languages.

The language is detected using the file extension.

### Adaptive Themes

Paw uses Catppuccin themes and automatically detects the terminal's appearance.

| Terminal appearance | Theme |
|---|---|
| Dark | Catppuccin Mocha |
| Light | Catppuccin Latte |
| Detection unavailable | Catppuccin Mocha |

The terminal's original background is preserved. Paw only applies foreground syntax colors.

### Plain Mode

Plain mode disables syntax highlighting while preserving terminal decorations and optional line numbering when displayed interactively.

```bash
paw --plain src/main.rs
```

This is useful when you want unhighlighted output or need to process file contents through other command-line utilities.

## Pipeline Usage

Paw supports Unix pipelines and can work with other command-line utilities.

### Read from stdin

```bash
cat src/main.rs | paw
```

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
paw -p src/main.rs | grep "fn main"
```

### Combine commands

```bash
paw -p src/main.rs | head -20 | wc -l
```

### Redirect output to a file

```bash
paw src/main.rs > output.txt
```

### Read redirected output

```bash
paw output.txt
```

### Terminal-aware output

Paw automatically detects whether stdout is connected to a terminal.

| Output destination | Behavior |
|---|---|
| Interactive terminal | Headers, separators, line numbers, and syntax highlighting |
| Redirected file | Plain content without terminal decorations |
| Unix pipeline | Plain content without terminal decorations |

Use `-p` when you explicitly want to disable syntax highlighting, regardless of the output destination.

## Command Reference

| Option | Description |
|---|---|
| `-n`, `--number` | Display line numbers |
| `-b`, `--number-nonblank` | Number non-empty lines only |
| `-p`, `--plain` | Disable syntax highlighting |
| `-h`, `--help` | Display help information |
| `-V`, `--version` | Display version information |

**Arguments:** Zero or more file paths can be supplied. When no files are supplied and stdin is piped, Paw reads from standard input.

## Error Handling

Paw reports file-reading errors to standard error (`stderr`).

For example:

```bash
paw missing.txt
```

Output:

```text
paw: cannot read 'missing.txt': No such file or directory
```

When processing multiple files, Paw continues reading the remaining files even if one or more files cannot be accessed.

### Exit Codes

| Exit code | Meaning |
|---|---|
| `0` | All files were read successfully |
| `1` | One or more files could not be read |

For example:

```bash
paw hello.txt missing.txt
echo $?
```

The program returns `1` because at least one file failed to load.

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

For stricter linting:

```bash
cargo clippy -- -D warnings
```

## Dependencies

Paw uses the following Rust crates:

- [Clap](https://crates.io/crates/clap) - Command-line argument parsing.
- [terminal_size](https://crates.io/crates/terminal_size) - Terminal dimension detection.
- [Syntect](https://crates.io/crates/syntect) - Syntax highlighting.
- [two-face](https://crates.io/crates/two-face) - Additional syntax definitions and embedded themes.
- [terminal-colorsaurus](https://crates.io/crates/terminal-colorsaurus) - Terminal color scheme detection.
- [thiserror](https://crates.io/crates/thiserror) - Error type implementation.

## Contributing

Contributions, bug reports, and suggestions are welcome.

1. Fork the repository.
2. Create a new branch for your changes.
3. Make your changes.
4. Run the formatter, tests, and Clippy.
5. Submit a pull request.

For larger changes, consider opening an issue first to discuss the proposed changes.

## License

Distributed under the MIT License. See [LICENSE](LICENSE) for more information.

---

Built with Rust 🦀