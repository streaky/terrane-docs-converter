use markdown::{Options, to_html_with_options};

/// Render GitHub-flavored Markdown, including tables, to HTML.
///
/// # Errors
/// Returns the parser diagnostic as display text.
pub fn markdown_to_html(markdown: String) -> Result<String, String> {
    to_html_with_options(&markdown, &Options::gfm()).map_err(|error| error.to_string())
}
