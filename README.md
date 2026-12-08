# paw 🐾

A simple command line file viewer written in Rust, inspired by Unix `cat` and `bat`.

## Features

- Read and display files.
- Display multiple files in one invocation.
- Show filenames as headers.
- Dynamic terminal-width separators.
- Colored error messages.
- Optional line numbering with `-N` or `-n`.
- Continue processing other files when one fails.

## Installation

Install using Cargo:

```bash
cargo install paw-cli
```

*Requires Rust and Cargo to be installed.*

## Usage

Display a file:

```bash
paw hello.txt
```

Display multiple files:

```bash
paw hello.txt world.txt
```

Display a file with line numbers:

```bash
paw -N hello.txt
```

You can also use `-n`:

```bash
paw -n hello.txt
```

## Building from Source

Clone the repository:

```bash
git clone https://github.com/abitimalsina-glitch/paw.git
cd paw
```

Build the project:

```bash
cargo build --release
```

The executable will be available at:

```bash
./target/release/paw
```

## Built With

- [Rust](https://www.rust-lang.org/)
- [terminal_size](https://crates.io/crates/terminal_size)

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
