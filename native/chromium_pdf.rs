use headless_chrome::{Browser, protocol::cdp::Page, types::PrintToPdfOptions};
use std::error::Error;
use std::io::Write;
use std::path::Path;

// Browser::new_tab returns Arc<Tab>, whose methods are currently unavailable
// through Terrane's projection. Keep the browser lifetime, DOM installation and
// atomic binary output here; HTML construction remains entirely in Terrane.
fn render_and_write(html: String, output: &str) -> Result<(), Box<dyn Error>> {
    let browser = Browser::default().map_err(|error| {
        format!("could not start Chromium: {error}; install Chromium/Chrome or set CHROME to its executable path")
    })?;
    let tab = browser.new_tab()?;
    let frame = tab.call_method(Page::GetFrameTree(None))?;
    tab.call_method(Page::SetDocumentContent {
        frame_id: frame.frame_tree.frame.id,
        html,
    })?;
    // Linear PDF output must expose on-run responses. Wait for the embedded
    // images and fonts before printing rather than depending on scheduling.
    tab.evaluate(
        "document.querySelectorAll('details').forEach(node => node.open = true); Promise.all(Array.from(document.images, image => image.decode())).then(() => document.fonts.ready)",
        true,
    )?;
    let bytes = tab.print_to_pdf(Some(PrintToPdfOptions {
        display_header_footer: Some(false),
        print_background: Some(true),
        prefer_css_page_size: Some(true),
        ..PrintToPdfOptions::default()
    }))?;
    let destination = Path::new(output);
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(&bytes)?;
    staged.persist(destination).map_err(|error| error.error)?;
    Ok(())
}

pub fn write_pdf(html: String, output: &str) -> String {
    match render_and_write(html, output) {
        Ok(()) => String::new(),
        Err(error) => error.to_string(),
    }
}
