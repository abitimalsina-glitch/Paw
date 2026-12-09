use clap::Parser;

#[derive(Parser)]
#[command(
    name = "paw",
    version,
    about = "A simple terminal file viewer"
)]
pub struct Cli {
    /// Files to display
    pub files: Vec<String>,

    /// Number all output lines
    #[arg(short = 'n', long = "number")]
    pub number: bool,
}
