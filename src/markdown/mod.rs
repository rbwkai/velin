//! Markdown -> Typst source.
//!
//! `blocks`    paragraphs, headings, lists, tables, code
//! `inlines`   text, emphasis, math, footnotes
//! `callouts`  Obsidian `> [!note]`
//! `links`     links, wikilinks, heading anchors
//! `images`    finding and loading pictures
//! `html`      the few HTML tags that are understood
//!
//! The generated code only *names* elements; their looks live in
//! `assets/theme/theme.typ`.

mod blocks;
mod callouts;
mod html;
mod images;
mod inlines;
mod links;

use std::collections::{HashMap, HashSet};
use std::path::Path;

use comrak::nodes::NodeValue;
use comrak::{Arena, Node, Options, parse_document};

use crate::math;
use crate::metadata::{self, Metadata};
use crate::palette::Palette;
use crate::preprocess::{self, Preprocessed};

const THEME: &str = include_str!("../../assets/theme/theme.typ");

pub struct Document {
    /// Complete Typst source (theme + content).
    pub source: String,
    /// Virtual files the source refers to.
    pub files: Vec<(String, Vec<u8>)>,
    pub warnings: Vec<String>,
}

struct Converter<'a> {
    pre: Preprocessed,
    meta: Metadata,
    math: math::Converter,
    images: images::Images,
    warnings: Vec<String>,
    /// Heading anchor -> label number.
    anchors: HashMap<String, usize>,
    headings: usize,
    footnotes: HashMap<String, Node<'a>>,
    /// Footnotes already printed, by label number.
    printed: HashMap<String, usize>,
    open_footnotes: HashSet<String>,
}

fn options() -> Options<'static> {
    let mut options = Options::default();
    let extension = &mut options.extension;
    extension.table = true;
    extension.strikethrough = true;
    extension.tasklist = true;
    extension.autolink = true;
    extension.footnotes = true;
    extension.inline_footnotes = true;
    extension.highlight = true;
    extension.wikilinks_title_after_pipe = true;
    options.parse.smart = true;
    options.parse.relaxed_tasklist_matching = true;
    options.parse.tasklist_in_table = false;
    options
}

/// A Typst string literal.
fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn optional(value: Option<&str>) -> String {
    value.filter(|v| !v.is_empty()).map_or_else(|| "none".into(), string)
}

/// `source` is the whole Markdown file; images are found relative to `folder`.
/// The document is set in the default palette.
pub fn convert(source: &str, folder: &Path, file_stem: &str) -> Document {
    convert_with(source, folder, file_stem, &Palette::default())
}

/// Like [`convert`], in the colours of `palette`.
pub fn convert_with(source: &str, folder: &Path, file_stem: &str, palette: &Palette) -> Document {
    let mut warnings = Vec::new();
    let (yaml, body, first_line) = metadata::split(source);
    let meta = yaml.map(|y| metadata::parse(y, &mut warnings)).unwrap_or_default();
    let pre = preprocess::run(body, first_line);
    let markdown = pre.markdown.clone();

    let arena = Arena::new();
    let root = parse_document(&arena, &markdown, &options());

    let mut converter = Converter {
        pre,
        meta,
        math: math::Converter::default(),
        images: images::Images::new(folder.to_path_buf()),
        warnings,
        anchors: HashMap::new(),
        headings: 0,
        footnotes: HashMap::new(),
        printed: HashMap::new(),
        open_footnotes: HashSet::new(),
    };
    converter.index(root);
    let content = converter.document(root);

    let meta = &converter.meta;
    let authors: String = meta.authors.iter().map(|a| format!("{},", string(a))).collect();
    let header = meta.header.as_deref().or(meta.title.as_deref());
    let setup = format!(
        "#show: book.with(\n  \
         title: {}, subtitle: {}, authors: ({authors}), date: {},\n  \
         header-text: {}, footer-text: {}, page-numbers: {}, toc: {},\n  \
         document-title: {},\n)\n",
        optional(meta.title.as_deref()),
        optional(meta.subtitle.as_deref()),
        optional(meta.date.as_deref()),
        optional(header),
        optional(meta.footer.as_deref()),
        meta.page_numbers,
        meta.toc,
        string(meta.title.as_deref().unwrap_or(file_stem)),
    );

    let mut files = std::mem::take(&mut converter.images.files);
    files.push(("/code.tmTheme".into(), palette.code_theme()));
    let source = format!("{}{THEME}\n{setup}\n{content}", palette.typst());
    Document { source, files, warnings: converter.warnings }
}

impl<'a> Converter<'a> {
    /// First pass: remember heading anchors and footnote definitions.
    fn index(&mut self, root: Node<'a>) {
        let mut number = 0;
        for node in root.descendants() {
            match &node.data.borrow().value {
                NodeValue::Heading(_) => {
                    let anchor = links::anchor(&self.pre.restore(&inlines::plain_text(node)));
                    self.anchors.entry(anchor).or_insert(number);
                    number += 1;
                }
                NodeValue::FootnoteDefinition(definition) => {
                    self.footnotes.insert(definition.name.clone(), node);
                }
                _ => {}
            }
        }
    }

    fn document(&mut self, root: Node<'a>) -> String {
        let mut children: Vec<Node<'a>> = root.children().collect();
        // `# Title` right under a `title:` property would print it twice.
        if let (Some(title), Some(first)) = (&self.meta.title, children.first())
            && matches!(&first.data.borrow().value, NodeValue::Heading(h) if h.level == 1)
            && links::anchor(&inlines::plain_text(first)) == links::anchor(title)
        {
            children.remove(0);
            self.headings += 1;
        }
        children
            .into_iter()
            .map(|node| {
                // Typst only allows page breaks outside quotes, lists, etc.
                if self.is_page_break(node) {
                    "#pagebreak(weak: true);".into()
                } else {
                    self.block(node)
                }
            })
            .filter(|b| !b.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}
