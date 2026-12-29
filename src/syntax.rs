use std::io::{self, BufRead, BufWriter, Write};
use std::path::Path;
use std::str;

use std::sync::OnceLock;

use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Style, Theme};
use syntect::parsing::SyntaxSet;

use terminal_colorsaurus::{QueryOptions, ThemeMode, theme_mode};
use two_face::theme::EmbeddedThemeName;

/// Detects the terminal color scheme, defaulting to Catppuccin Mocha.
fn detect_theme() -> EmbeddedThemeName {
    match theme_mode(QueryOptions::default()) {
        Ok(ThemeMode::Light) => EmbeddedThemeName::CatppuccinLatte,
        _ => EmbeddedThemeName::CatppuccinMocha,
    }
}

/// Returns the cached syntax definitions.
fn syntax_set() -> &'static SyntaxSet {
    static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();

    SYNTAXES.get_or_init(two_face::syntax::extra_newlines)
}

/// Returns the cached terminal theme.
fn theme() -> &'static Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();

    THEME.get_or_init(|| {
        two_face::theme::extra()
            .get(detect_theme())
            .clone()
    })
}

/// Writes a combined ANSI sequence for a syntax style.
fn write_style<W: Write>(
    output: &mut W,
    style: Style,
) -> io::Result<()> {
    let foreground = style.foreground;
    let background = style.background;

    write!(
        output,
        "\x1b[0;38;2;{};{};{};48;2;{};{};{}",
        foreground.r,
        foreground.g,
        foreground.b,
        background.r,
        background.g,
        background.b,
    )?;

    if style.font_style.contains(FontStyle::BOLD) {
        output.write_all(b";1")?;
    }

    if style.font_style.contains(FontStyle::ITALIC) {
        output.write_all(b";3")?;
    }

    if style.font_style.contains(FontStyle::UNDERLINE) {
        output.write_all(b";4")?;
    }

    output.write_all(b"m")
}

/// Reads and highlights content incrementally.
///
/// Syntax highlighting state is maintained between lines.
/// Invalid UTF-8 lines are written without highlighting.
pub fn highlight_reader<R: BufRead, W: Write>(
    reader: &mut R,
    output: &mut W,
    file_name: &str,
) -> io::Result<()> {
    let syntaxes = syntax_set();

    let path = Path::new(file_name);

    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");

    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("");

    let mut output = BufWriter::with_capacity(64 * 1024, output);

    // Resolve syntax using the filename first, then its extension.
    let syntax = syntaxes
        .find_syntax_by_name(name)
        .or_else(|| syntaxes.find_syntax_by_extension(extension));

    // Unknown file types do not need syntax highlighting.
    let Some(syntax) = syntax else {
        io::copy(reader, &mut output)?;
        return output.flush();
    };

    let mut highlighter = HighlightLines::new(syntax, theme());
    let mut line = Vec::new();

    loop {
        line.clear();

        let bytes_read = reader.read_until(b'\n', &mut line)?;

        if bytes_read == 0 {
            break;
        }

        // Syntect expects UTF-8. Preserve invalid input as raw bytes.
        let Ok(text) = str::from_utf8(&line) else {
            output.write_all(&line)?;
            continue;
        };

        let ranges = highlighter
            .highlight_line(text, syntaxes)
            .map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    error.to_string(),
                )
            })?;

        let mut current_style: Option<Style> = None;

        for (style, text) in ranges {
            if text.is_empty() {
                continue;
            }

            if current_style != Some(style) {
                write_style(&mut output, style)?;
                current_style = Some(style);
            }

            output.write_all(text.as_bytes())?;
        }

        if current_style.is_some() {
            output.write_all(b"\x1b[0m")?;
        }
    }

    output.flush()
}
