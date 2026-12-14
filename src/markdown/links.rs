//! Links, wikilinks and heading anchors.

use comrak::Node;

use super::images::percent_decode;
use super::inlines::plain_text;
use super::{Converter, string};

/// Make `#My Heading`, `#my-heading` and `[[#My Heading]]` compare equal.
pub(super) fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

impl<'a> Converter<'a> {
    pub(super) fn link(&mut self, node: Node<'a>, url: &str, in_heading: bool) -> String {
        let url = self.pre.restore(url);
        let body = self.inlines(node, in_heading);
        if let Some(target) = url.strip_prefix('#') {
            return match self.anchors.get(&anchor(&percent_decode(target))) {
                Some(label) => format!("#link(<h-{label}>)[{body}];"),
                None => format!("#wikilink[{body}];"),
            };
        }
        let external = url.contains("://") || url.starts_with("mailto:") || url.starts_with("tel:");
        if external && url.len() < 8000 {
            format!("#link({})[{body}];", string(&url))
        } else {
            // A link to another local file has nowhere to go inside a PDF.
            format!("#wikilink[{body}];")
        }
    }

    /// `[[page]]`, `[[page|label]]`, `[[#heading]]`
    pub(super) fn wikilink(&mut self, node: Node<'a>, url: &str) -> String {
        let target = percent_decode(&self.pre.restore(url));
        let (page, section) = target.split_once('#').unwrap_or((&target, ""));
        let mut label = self.pre.restore(&plain_text(node));
        if percent_decode(&label) == target {
            label = match (page, section) {
                ("", s) => s.to_string(),
                (p, "") => p.to_string(),
                (p, s) => format!("{p} › {s}"),
            };
            // `[[#The $n$ case]]` should not show its dollar signs.
            label.retain(|c| c != '$' && c != '`');
        }
        let body = format!("#{};", string(&label));
        match self.anchors.get(&anchor(section)) {
            Some(n) if page.is_empty() => format!("#link(<h-{n}>)[{body}];"),
            _ => format!("#wikilink[{body}];"),
        }
    }
}
