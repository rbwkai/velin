//! velin: Markdown -> a LaTeX-style PDF.
//!
//! preprocess  -> cut out math, comments, embeds
//! metadata    -> read the front matter
//! markdown    -> turn the document into Typst source (uses `math`)
//! palette     -> the accent colours the theme is set in
//! engine      -> typeset the Typst source into a PDF

pub mod engine;
pub mod markdown;
pub mod math;
pub mod metadata;
pub mod palette;
pub mod preprocess;

use std::path::Path;

use anyhow::{Context, Result};

use palette::Palette;

pub struct Report {
    pub pages: usize,
    pub warnings: Vec<String>,
}

fn read(input: &Path, palette: &Palette) -> Result<markdown::Document> {
    let source = std::fs::read_to_string(input)
        .with_context(|| format!("cannot read {}", input.display()))?;
    let folder = match input.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("document");
    let mut document = markdown::convert_with(&source, folder, stem, palette);
    let missing = engine::missing_glyphs(&source);
    if !missing.is_empty() {
        let shown: String = missing.iter().take(12).flat_map(|&c| [c, ' ']).collect();
        document.warnings.push(format!(
            "no built-in font has {} character(s), they will be blank: {}",
            missing.len(),
            shown.trim_end()
        ));
    }
    Ok(document)
}

/// The generated Typst source, for debugging.
pub fn typst_source(input: &Path, palette: &Palette) -> Result<String> {
    Ok(read(input, palette)?.source)
}

/// Convert the Markdown file `input` into the PDF `output`.
pub fn build(input: &Path, output: &Path, palette: &Palette) -> Result<Report> {
    let document = read(input, palette)?;
    let rendered = engine::render(document.source, document.files)?;
    std::fs::write(output, rendered.pdf)
        .with_context(|| format!("cannot write {}", output.display()))?;
    Ok(Report { pages: rendered.pages, warnings: document.warnings })
}
