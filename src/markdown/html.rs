//! The handful of HTML that Obsidian notes commonly use. Other tags are
//! dropped (their text is kept).

use comrak::Node;
use comrak::nodes::NodeValue;

use super::{Converter, string};

/// HTML tag -> theme/Typst function wrapping its content.
const WRAPPERS: &[(&str, &str)] = &[
    ("u", "underline"),
    ("sub", "sub"),
    ("sup", "super"),
    ("mark", "highlight"),
    ("kbd", "kbd"),
    ("b", "strong"),
    ("strong", "strong"),
    ("i", "emph"),
    ("em", "emph"),
    ("s", "strike"),
    ("del", "strike"),
];

fn tag_name(tag: &str) -> String {
    tag.trim_start_matches(['<', '/'])
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}

impl Converter<'_> {
    /// `open` holds the names of the tags still open in this paragraph.
    pub(super) fn html_inline(&mut self, tag: &str, open: &mut Vec<String>) -> String {
        if tag.starts_with("<!--") {
            return String::new();
        }
        let name = tag_name(tag);
        if name == "br" {
            return "#linebreak();".into();
        }
        let Some(&(_, function)) = WRAPPERS.iter().find(|w| w.0 == name) else {
            return String::new();
        };
        if tag.starts_with("</") {
            // Only close the innermost tag; ignore mismatches.
            if open.last() == Some(&name) {
                open.pop();
                return "];".into();
            }
            return String::new();
        }
        if tag.ends_with("/>") {
            return String::new();
        }
        open.push(name);
        format!("#{function}[")
    }

    /// The usual Obsidian way to force a new page when exporting.
    pub(super) fn is_page_break(&self, node: Node<'_>) -> bool {
        matches!(&node.data.borrow().value, NodeValue::HtmlBlock(h)
            if h.literal.contains("page-break") || h.literal.contains("pagebreak"))
    }

    pub(super) fn html_block(&mut self, html: &str) -> String {
        let mut text = String::new();
        let mut rest = html;
        while let Some(start) = rest.find('<') {
            text.push_str(&rest[..start]);
            let end = if rest[start..].starts_with("<!--") {
                rest[start..].find("-->").map(|i| start + i + 3)
            } else {
                rest[start..].find('>').map(|i| start + i + 1)
            };
            let Some(end) = end else {
                rest = "";
                break;
            };
            rest = &rest[end..];
        }
        text.push_str(rest);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() { String::new() } else { format!("#{};", string(&text)) }
    }
}
