//! Typst source -> PDF bytes.

mod fonts;
mod world;

use anyhow::{Result, anyhow};
use typst::WorldExt;
use typst::diag::SourceDiagnostic;
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

use world::BookWorld;

pub struct Output {
    pub pdf: Vec<u8>,
    pub pages: usize,
}

pub fn render(source: String, files: Vec<(String, Vec<u8>)>) -> Result<Output> {
    let world = BookWorld::new(source, files);
    let document =
        typst::compile::<PagedDocument>(&world).output.map_err(|errors| report(&world, &errors))?;
    let options = PdfOptions {
        creator: typst::foundations::Smart::Custom(Some("velin".into())),
        // Accessibility tagging is off: Typst 0.15 can crash while tagging a
        // link that sits next to a display equation.
        tagged: false,
        ..PdfOptions::default()
    };
    let pdf = typst_pdf::pdf(&document, &options).map_err(|errors| report(&world, &errors))?;
    Ok(Output { pdf, pages: document.pages().len() })
}

/// Non-ASCII characters of `text` that none of the built-in fonts can draw.
pub fn missing_glyphs(text: &str) -> Vec<char> {
    let fonts = fonts::load();
    let mut seen = std::collections::BTreeSet::new();
    for c in text.chars() {
        // Skip ASCII, invisible joiners and variation selectors.
        if c.is_ascii()
            || c.is_whitespace()
            || c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}')
        {
            continue;
        }
        if !fonts.iter().any(|f| f.info().coverage.contains(c as u32)) {
            seen.insert(c);
        }
    }
    seen.into_iter().collect()
}

/// Turn compiler diagnostics into one readable error.
fn report(world: &BookWorld, errors: &[SourceDiagnostic]) -> anyhow::Error {
    use typst::World;
    let mut message = String::from("typesetting failed");
    for error in errors.iter().take(5) {
        message.push_str(&format!("\n  - {}", error.message));
        if let Some(range) = world.range(error.span)
            && let Ok(source) = world.source(world.main())
            && let Some(line) = source.lines().byte_to_line(range.start)
            && let Some(text) = source.text().lines().nth(line)
        {
            let snippet: String = text.chars().take(160).collect();
            message.push_str(&format!("\n    near: {snippet}"));
        }
    }
    anyhow!(message)
}
