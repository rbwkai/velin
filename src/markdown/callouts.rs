//! Obsidian callouts: `> [!tip] Optional title`.
//! Their colours are set in `assets/theme/theme.typ`.

use comrak::Node;
use comrak::nodes::NodeValue;

use super::{Converter, string};

/// `[!type]-  rest` -> (type, rest)
fn header(text: &str) -> Option<(String, &str)> {
    let after = text.strip_prefix("[!")?;
    let (kind, rest) = after.split_once(']')?;
    let rest = rest.strip_prefix(['+', '-', '\u{2013}']).unwrap_or(rest);
    Some((kind.trim().to_ascii_lowercase(), rest.trim_start()))
}

impl<'a> Converter<'a> {
    /// `None` when the block quote is an ordinary quote.
    pub(super) fn callout(&mut self, quote: Node<'a>) -> Option<String> {
        let first = quote.first_child()?;
        if !matches!(first.data.borrow().value, NodeValue::Paragraph) {
            return None;
        }
        let marker = first.first_child()?;
        let (kind, rest) = match &marker.data.borrow().value {
            NodeValue::Text(text) => header(text).map(|(k, r)| (k, r.to_string()))?,
            _ => return None,
        };
        if let NodeValue::Text(text) = &mut marker.data.borrow_mut().value {
            *text = rest.into();
        }

        // The first line is the title, the rest of the paragraph is body.
        let children: Vec<Node<'a>> = first.children().collect();
        let split = children
            .iter()
            .position(|c| {
                matches!(c.data.borrow().value, NodeValue::SoftBreak | NodeValue::LineBreak)
            })
            .unwrap_or(children.len());
        let mut title = self.inline_list(&children[..split], true);
        if title.is_empty() {
            let mut name = kind.clone();
            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            title = format!("#{};", string(&name));
        }

        let mut body = Vec::new();
        if split < children.len() {
            body.push(self.inline_list(&children[split + 1..], false));
        }
        for block in quote.children().skip(1) {
            body.push(self.block(block));
        }
        body.retain(|b| !b.is_empty());
        Some(format!("#callout({}, [{title}], [{}]);", string(&kind), body.join("\n\n")))
    }
}
