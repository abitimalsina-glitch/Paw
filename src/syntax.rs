use std::path::Path;
use std::sync::OnceLock;

use syntect::easy::HighlightLines;
use syntect::util::{LinesWithEndings, as_24_bit_terminal_escaped};

use terminal_colorsaurus::{QueryOptions, ThemeMode, theme_mode};
use two_face::theme::EmbeddedThemeName;

/// Detects the terminal's color scheme and selects the corresponding theme.
///
/// Falls back to Catppuccin Mocha if the terminal's color scheme
/// cannot be determined.
fn detect_theme() -> EmbeddedThemeName {
    match theme_mode(QueryOptions::default()) {
        Ok(ThemeMode::Light) => EmbeddedThemeName::CatppuccinLatte,
        Ok(ThemeMode::Dark) => EmbeddedThemeName::CatppuccinMocha,
        Err(_) => EmbeddedThemeName::CatppuccinMocha,
    }
}

/// Applies syntax highlighting to file contents.
///
/// Determines the appropriate syntax definition from the file extension,
/// selects a theme based on the terminal's color scheme, and converts
/// the highlighted output into ANSI escape sequences.
pub fn highlight_content(content: &str, file_name: &str) -> String {
    // Load the embedded syntax definitions and color themes.
    let syntax_set = two_face::syntax::extra_newlines();
    let theme_set = two_face::theme::extra();

    // Cache the detected terminal theme for the lifetime of the process.
    static THEME: OnceLock<EmbeddedThemeName> = OnceLock::new();

    let theme_name = THEME.get_or_init(detect_theme);
    let theme = &theme_set[*theme_name];

    // Extract the file extension for syntax identification.
    let extension = Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");

    // Resolve the syntax definition, falling back to plain text
    // when the file extension is unsupported or unavailable.
    let syntax = syntax_set
        .find_syntax_by_extension(extension)
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

    // Initialize the syntax highlighter with the selected syntax and theme.
    let mut highlighter = HighlightLines::new(syntax, theme);

    let mut output = String::new();

    // Process the contents line by line while preserving line endings.
    for line in LinesWithEndings::from(content) {
        let ranges = highlighter
            .highlight_line(line, &syntax_set)
            .expect("Failed to highlight syntax");

        // Convert highlighted regions into 24-bit ANSI escape sequences.
        // Preserve the terminal's existing background color.
        output.push_str(&as_24_bit_terminal_escaped(&ranges, false));
    }

    output
}