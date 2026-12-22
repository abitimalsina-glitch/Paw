
use std::path::Path;
use std::sync::OnceLock;

use syntect::easy::HighlightLines;
use syntect::util::{as_24_bit_terminal_escaped, LinesWithEndings};

use terminal_colorsaurus::{theme_mode, QueryOptions, ThemeMode};
use two_face::theme::EmbeddedThemeName;

fn detect_theme() -> EmbeddedThemeName {
    match theme_mode(QueryOptions::default()) {
        Ok(ThemeMode::Light) => EmbeddedThemeName::CatppuccinLatte,
        Ok(ThemeMode::Dark) => EmbeddedThemeName::CatppuccinMocha,
        Err(_) => EmbeddedThemeName::CatppuccinMocha,
    }
}

pub fn highlight_content(content: &str, file_name: &str) -> String {
    // Load syntax definitions and themes.
    let syntax_set = two_face::syntax::extra_newlines();
    let theme_set = two_face::theme::extra();

    // Detect the terminal theme once per process.
    static THEME: OnceLock<EmbeddedThemeName> = OnceLock::new();

    let theme_name = THEME.get_or_init(detect_theme);
    let theme = &theme_set[*theme_name];

    // Get the file extension.
    let extension = Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");

    // Detect the programming language.
    let syntax = syntax_set
        .find_syntax_by_extension(extension)
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());

    // Create the highlighter.
    let mut highlighter = HighlightLines::new(syntax, theme);

    let mut output = String::new();

    // Highlight each line.
    for line in LinesWithEndings::from(content) {
        let ranges = highlighter
            .highlight_line(line, &syntax_set)
            .expect("Failed to highlight syntax");

        // Preserve the terminal's original background.
        output.push_str(&as_24_bit_terminal_escaped(&ranges, false));
    }

    output
}

