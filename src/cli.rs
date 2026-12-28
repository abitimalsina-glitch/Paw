use clap::builder::styling::{AnsiColor, Effects};
use clap::{ColorChoice, Parser, builder::Styles};

/// Command-line arguments for Paw.
#[derive(Parser)]
#[command(
    name = "paw",
    version,
    about = "A lightweight terminal-based file reader",
    color = ColorChoice::Always,
    styles = Styles::styled()
        .header(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .usage(AnsiColor::Green.on_default() | Effects::BOLD)
        .literal(AnsiColor::Blue.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Magenta.on_default())
        .error(AnsiColor::Red.on_default() | Effects::BOLD)
        .valid(AnsiColor::Green.on_default() | Effects::BOLD)
        .invalid(AnsiColor::Red.on_default() | Effects::BOLD)
)]
pub struct Cli {
    /// Paths of files to read and display.
    pub files: Vec<String>,

    /// Display line numbers alongside file contents.
    #[arg(short = 'n', long = "number")]
    pub number: bool,

    /// Disable syntax highlighting and display plain file contents.
    #[arg(short = 'p', long = "plain")]
    pub plain: bool,

    /// Display line numbers for non-empty lines only.
    #[arg(short = 'b', long = "number-nonblank")]
    pub number_nonblank: bool,
}
