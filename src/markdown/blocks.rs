//! Block-level elements.

use comrak::Node;
use comrak::nodes::{ListType, NodeValue, TableAlignment};

use super::inlines::plain_text;
use super::{Converter, string};

impl<'a> Converter<'a> {
    /// All block children of `node`.
    pub(super) fn blocks(&mut self, node: Node<'a>, separator: &str) -> String {
        node.children()
            .map(|child| self.block(child))
            .filter(|b| !b.is_empty())
            .collect::<Vec<_>>()
            .join(separator)
    }

    pub(super) fn block(&mut self, node: Node<'a>) -> String {
        let value = node.data.borrow().value.clone();
        match value {
            NodeValue::Paragraph => self.paragraph(node),
            NodeValue::Heading(heading) => {
                let label = self.headings;
                self.headings += 1;
                let content = self.inlines(node, true);
                format!("#heading(level: {})[{content}] <h-{label}>", heading.level)
            }
            NodeValue::ThematicBreak(_) => "#thematic-break();".into(),
            NodeValue::BlockQuote => match self.callout(node) {
                Some(callout) => callout,
                None => format!("#quote(block: true)[{}];", self.blocks(node, "\n\n")),
            },
            NodeValue::List(list) => {
                let ordered = list.list_type == ListType::Ordered;
                self.list(node, ordered, list.start, list.tight)
            }
            NodeValue::CodeBlock(block) => {
                let info = self.pre.restore(&block.info);
                let language = info
                    .split([' ', ',', '{'])
                    .find(|s| !s.is_empty())
                    .unwrap_or("")
                    .trim_start_matches('.')
                    .to_ascii_lowercase();
                let code = self.pre.restore(&block.literal);
                let code = code.strip_suffix('\n').unwrap_or(&code);
                if language == "math" {
                    return self.equation(code, true, None);
                }
                let language = if language.is_empty() { "none".into() } else { string(&language) };
                format!("#code-block({language}, {});", string(code))
            }
            NodeValue::Table(table) => self.table(node, &table.alignments),
            NodeValue::HtmlBlock(html) => {
                let literal = self.pre.restore(&html.literal);
                self.html_block(&literal)
            }
            // Printed where they are referenced.
            NodeValue::FootnoteDefinition(_) => String::new(),
            _ => self.blocks(node, "\n\n"),
        }
    }

    fn paragraph(&mut self, node: Node<'a>) -> String {
        let images: Vec<Node<'a>> = node
            .children()
            .filter(|c| match &c.data.borrow().value {
                NodeValue::SoftBreak => false,
                NodeValue::Text(t) => !t.trim().is_empty(),
                _ => true,
            })
            .collect();
        // Pictures on their own line(s) are centred, with a caption.
        if !images.is_empty()
            && images.iter().all(|c| matches!(c.data.borrow().value, NodeValue::Image(_)))
        {
            return images
                .into_iter()
                .map(|i| self.image(i, true))
                .collect::<Vec<_>>()
                .join("\n\n");
        }
        let content = self.inlines(node, false);
        // A short lead-in travels with the code, table or display equation it
        // introduces, so it is not left stranded at the foot of a page.
        let introduces = node.next_sibling().is_some_and(|next| match &next.data.borrow().value {
            NodeValue::CodeBlock(_) | NodeValue::Table(_) => true,
            NodeValue::Paragraph => {
                next.first_child().is_some_and(|first| self.edge_is_display(first, false))
            }
            _ => false,
        });
        if introduces && plain_text(node).chars().count() <= 220 {
            format!("#block(sticky: true, width: 100%)[{content}];")
        } else {
            content
        }
    }

    fn list(&mut self, node: Node<'a>, ordered: bool, start: usize, tight: bool) -> String {
        let separator = if tight { "\n" } else { "\n\n" };
        let items: Vec<(Option<Option<char>>, String)> = node
            .children()
            .map(|item| {
                let task = match &item.data.borrow().value {
                    NodeValue::TaskItem(task) => Some(task.symbol),
                    _ => None,
                };
                (task, self.blocks(item, separator))
            })
            .collect();

        if items.iter().any(|(task, _)| task.is_some()) {
            let entries: String = items
                .iter()
                .map(|(task, body)| {
                    let state = match task {
                        None => "none",
                        Some(None) => "false",
                        Some(Some(' ')) => "false",
                        Some(Some(_)) => "true",
                    };
                    format!("({state}, [{body}]),")
                })
                .collect();
            return format!("#task-list(tight: {tight}, ({entries}));");
        }

        let entries: String = items.iter().map(|(_, body)| format!("[{body}],")).collect();
        if ordered {
            format!("#enum(tight: {tight}, start: {start}, {entries});")
        } else {
            format!("#list(tight: {tight}, {entries});")
        }
    }

    fn table(&mut self, node: Node<'a>, alignments: &[TableAlignment]) -> String {
        let aligns: String = alignments
            .iter()
            .map(|a| match a {
                TableAlignment::Center => "center,",
                TableAlignment::Right => "right,",
                _ => "left,",
            })
            .collect();
        let mut header = String::new();
        let mut body = String::new();
        for row in node.children() {
            let is_header = matches!(&row.data.borrow().value, NodeValue::TableRow(r) if r.header);
            let cells: String =
                row.children().map(|cell| format!("[{}],", self.inlines(cell, false))).collect();
            if is_header {
                header.push_str(&cells);
            } else {
                body.push_str(&cells);
                body.push('\n');
            }
        }
        format!("#md-table(({aligns}), ({header}), (\n{body}));")
    }
}
