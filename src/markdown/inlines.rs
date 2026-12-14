//! Inline elements.

use comrak::Node;
use comrak::nodes::NodeValue;

use super::images::{self, percent_decode as decoded};
use super::{Converter, string};
use crate::preprocess::{Piece, split};

/// The visible text of a node, without formatting.
pub(super) fn plain_text(node: Node<'_>) -> String {
    node.descendants()
        .filter_map(|n| match &n.data.borrow().value {
            NodeValue::Text(t) => Some(t.to_string()),
            NodeValue::Code(c) => Some(c.literal.clone()),
            NodeValue::SoftBreak | NodeValue::LineBreak => Some(" ".into()),
            _ => None,
        })
        .collect()
}

fn text(content: &str) -> String {
    if content.is_empty() { String::new() } else { format!("#{};", string(content)) }
}

/// Plain text, with Obsidian `#tags` picked out.
fn text_with_tags(content: &str) -> String {
    let mut out = String::new();
    let mut done = 0;
    for (at, _) in content.match_indices('#') {
        if at < done || !(at == 0 || content[..at].ends_with([' ', '(', '\u{a0}'])) {
            continue;
        }
        let name: String = content[at + 1..]
            .chars()
            .take_while(|&c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'))
            .collect();
        if !name.chars().any(char::is_alphabetic) {
            continue;
        }
        out.push_str(&text(&content[done..at]));
        done = at + 1 + name.len();
        out.push_str(&format!("#md-tag({});", string(&content[at..done])));
    }
    out.push_str(&text(&content[done..]));
    out
}

impl<'a> Converter<'a> {
    /// All inline children of `node`. In headings, equations stay inline.
    pub(super) fn inlines(&mut self, node: Node<'a>, in_heading: bool) -> String {
        let children: Vec<Node<'a>> = node.children().collect();
        self.inline_list(&children, in_heading)
    }

    pub(super) fn inline_list(&mut self, nodes: &[Node<'a>], in_heading: bool) -> String {
        let mut out = String::new();
        // Closers of HTML tags opened in this run, so brackets stay balanced.
        let mut tags: Vec<String> = Vec::new();
        for (i, &node) in nodes.iter().enumerate() {
            if matches!(node.data.borrow().value, NodeValue::SoftBreak) {
                let around_display = (i > 0 && self.edge_is_display(nodes[i - 1], true))
                    || nodes.get(i + 1).is_some_and(|n| self.edge_is_display(n, false));
                if !around_display {
                    out.push_str(if self.meta.strict_line_breaks || in_heading {
                        "#\" \";"
                    } else {
                        "#linebreak();"
                    });
                }
                continue;
            }
            if let NodeValue::HtmlInline(tag) = &node.data.borrow().value {
                out.push_str(&self.html_inline(tag, &mut tags));
                continue;
            }
            out.push_str(&self.inline(node, in_heading));
        }
        while tags.pop().is_some() {
            out.push_str("];");
        }
        out
    }

    /// Does this node end (or start) with a display equation?
    pub(super) fn edge_is_display(&self, node: Node<'a>, end: bool) -> bool {
        let NodeValue::Text(content) = &node.data.borrow().value else { return false };
        let pieces = split(content);
        let mut pieces: Vec<_> = pieces.iter().collect();
        if end {
            pieces.reverse();
        }
        pieces
            .into_iter()
            .find(|p| !matches!(p, Piece::Text(t) if t.trim().is_empty()))
            .is_some_and(|p| matches!(p, Piece::Math(i) if self.pre.math[*i].display))
    }

    /// Text that may contain math placeholders.
    pub(super) fn rich_text(&mut self, content: &str, in_heading: bool) -> String {
        let mut out = String::new();
        for piece in split(content) {
            match piece {
                Piece::Text(t) => out.push_str(&text_with_tags(t)),
                Piece::Math(i) => {
                    let Some(math) = self.pre.math.get(i).cloned() else { continue };
                    let display = math.display && !in_heading;
                    out.push_str(&self.equation(&math.latex, display, Some(math.line)));
                }
            }
        }
        out
    }

    /// One equation. A command velin cannot handle is shown as source in the
    /// PDF and reported, so one typo never blocks the whole document.
    pub(super) fn equation(&mut self, latex: &str, display: bool, line: Option<usize>) -> String {
        match self.math.convert(latex, display) {
            Ok(typst) => typst,
            Err(problem) => {
                let place = line.map_or_else(String::new, |l| format!("line {l}: "));
                self.warnings.push(format!("{place}math: {problem}"));
                format!("#math-error({display}, {});", string(latex.trim()))
            }
        }
    }

    fn inline(&mut self, node: Node<'a>, in_heading: bool) -> String {
        let value = node.data.borrow().value.clone();
        let wrap = |name: &str, body: String| format!("#{name}[{body}];");
        match value {
            NodeValue::Text(content) => self.rich_text(&content, in_heading),
            NodeValue::LineBreak => "#linebreak();".into(),
            NodeValue::Code(code) => {
                format!("#raw({});", string(&self.pre.restore(&code.literal)))
            }
            NodeValue::Emph(_) => wrap("emph", self.inlines(node, in_heading)),
            NodeValue::Strong(_) => wrap("strong", self.inlines(node, in_heading)),
            NodeValue::Strikethrough(_) => wrap("strike", self.inlines(node, in_heading)),
            NodeValue::Highlight => wrap("highlight", self.inlines(node, in_heading)),
            NodeValue::Link(link) => self.link(node, &link.url, in_heading),
            NodeValue::WikiLink(link) => self.wikilink(node, &link.url),
            NodeValue::Image(_) => self.image(node, false),
            NodeValue::FootnoteReference(reference) => self.footnote(&reference.name),
            _ => self.inlines(node, in_heading),
        }
    }

    fn footnote(&mut self, name: &str) -> String {
        if let Some(label) = self.printed.get(name) {
            return format!("#footnote(<fn-{label}>);");
        }
        let Some(&definition) = self.footnotes.get(name) else {
            return text(&format!("[^{name}]"));
        };
        if !self.open_footnotes.insert(name.to_string()) {
            return String::new();
        }
        let body = self.blocks(definition, "\n\n");
        self.open_footnotes.remove(name);
        let label = self.printed.len();
        self.printed.insert(name.to_string(), label);
        format!("#[#footnote[{body}]<fn-{label}>];")
    }

    /// `![alt|300](file)` or an `![[embed]]`.
    pub(super) fn image(&mut self, node: Node<'a>, block: bool) -> String {
        let NodeValue::Image(link) = node.data.borrow().value.clone() else {
            return String::new();
        };
        let alt = self.pre.restore(&plain_text(node));
        let url = self.pre.restore(&link.url);
        let embed = url.strip_prefix(crate::preprocess::EMBED_SCHEME);
        // comrak percent-encodes URLs; the loader decodes them again.
        let target = embed.unwrap_or(&url);

        // A trailing `|300` or `|300x200` is the width in pixels.
        let (mut caption, mut width) = (alt.as_str(), None);
        let (head, tail) = alt.rsplit_once('|').unwrap_or(("", &alt));
        if let Ok(pixels) = tail.split('x').next().unwrap_or("").trim().parse::<f32>() {
            caption = head;
            width = Some(pixels);
        }
        if embed.is_some() {
            caption = "";
            if images::extension(&decoded(target)).is_none() {
                self.warnings
                    .push(format!("note embeds are not supported: ![[{}]]", decoded(target)));
                return format!("#wikilink[{}];", text(&decoded(target)));
            }
        }

        match self.images.load(target) {
            Ok(path) => {
                let width = width.map_or_else(|| "auto".into(), |w| format!("{}pt", w * 0.75));
                let caption = if block && !caption.is_empty() {
                    format!("[{}]", text(caption))
                } else {
                    "none".into()
                };
                format!(
                    "#md-image({}, width: {width}, caption: {caption}, block-image: {block});",
                    string(&path)
                )
            }
            Err(problem) => {
                self.warnings.push(format!("image {}: {problem}", decoded(target)));
                let label = if caption.is_empty() { decoded(target) } else { caption.into() };
                let missing = format!("#missing-image({});", string(&label));
                if target.starts_with("http") {
                    format!("#link({})[{missing}];", string(target))
                } else {
                    missing
                }
            }
        }
    }
}
