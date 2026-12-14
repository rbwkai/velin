//! Obsidian-style properties (YAML front matter).
//!
//! To add a property: add a field here, read it in `parse`, and pass it to the
//! `book` function in `markdown/mod.rs` and `assets/theme/theme.typ`.

use serde_yaml_ng::Value;

#[derive(Debug)]
pub struct Metadata {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub date: Option<String>,
    /// `None` = default (the title), `Some("")` = no running header.
    pub header: Option<String>,
    pub footer: Option<String>,
    pub page_numbers: bool,
    pub toc: bool,
    /// Obsidian's setting of the same name: join single newlines.
    pub strict_line_breaks: bool,
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            title: None,
            subtitle: None,
            authors: Vec::new(),
            date: None,
            header: None,
            footer: None,
            page_numbers: true,
            toc: false,
            strict_line_breaks: false,
        }
    }
}

/// Split off the front matter. Returns the YAML (if any), the Markdown body,
/// and the file line on which the body starts.
pub fn split(source: &str) -> (Option<&str>, &str, usize) {
    let source = source.trim_start_matches('\u{feff}');
    let mut lines = source.split_inclusive('\n');
    let Some(first) = lines.next().filter(|l| l.trim_end() == "---") else {
        return (None, source, 1);
    };
    let mut offset = first.len();
    for (number, line) in lines.enumerate() {
        if matches!(line.trim_end(), "---" | "...") {
            let yaml = &source[first.len()..offset];
            return (Some(yaml), &source[offset + line.len()..], number + 3);
        }
        offset += line.len();
    }
    (None, source, 1)
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn boolean(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        Value::String(s) => match s.to_ascii_lowercase().as_str() {
            "true" | "yes" | "on" => Some(true),
            "false" | "no" | "off" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// Header/footer: text, or `false` to switch it off.
fn running(value: &Value) -> Option<String> {
    if boolean(value) == Some(false) {
        return Some(String::new());
    }
    scalar(value)
}

/// YAML does not allow a plain value to begin with `@` or a backtick (both are
/// reserved), so `footer: @velin` is an error and the whole front matter would
/// be lost. Obsidian users write exactly that, so such values are quoted.
/// Values that already parse are never touched: this only runs after a failure.
fn quote_reserved(yaml: &str) -> String {
    fn reserved(text: &str) -> bool {
        text.starts_with(['@', '`'])
    }
    fn quoted(text: &str) -> String {
        format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
    }
    /// A value, with any trailing ` # comment` kept outside the quotes.
    fn value(text: &str) -> String {
        let (text, comment) = match text.find(" #") {
            Some(at) => (&text[..at], &text[at..]),
            None => (text, ""),
        };
        let text = text.trim_end();
        if reserved(text) {
            format!("{}{comment}", quoted(text))
        } else if let Some(items) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            // A one-line list: quote the items that need it.
            let items: Vec<String> = items
                .split(',')
                .map(|item| {
                    let item = item.trim();
                    if reserved(item) { quoted(item) } else { item.to_string() }
                })
                .collect();
            format!("[{}]{comment}", items.join(", "))
        } else {
            format!("{text}{comment}")
        }
    }

    let mut out = String::with_capacity(yaml.len() + 16);
    // Indent of the key that opened a `|` or `>` block: its text is left alone.
    let mut block: Option<usize> = None;
    for line in yaml.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let ending = &line[body.len()..];
        let indent = body.len() - body.trim_start().len();
        if let Some(parent) = block {
            if body.trim().is_empty() || indent > parent {
                out.push_str(line);
                continue;
            }
            block = None;
        }
        let mut rest = body.trim_start();
        while let Some(after) = rest.strip_prefix("- ") {
            rest = after.trim_start();
        }
        // `key: value`, or a bare list item.
        let (key, val) = match rest.find(": ") {
            Some(at) if !rest.starts_with(['"', '\'']) => {
                (&rest[..at + 2], rest[at + 2..].trim_start())
            }
            _ => ("", rest),
        };
        if val.starts_with(['|', '>']) {
            block = Some(indent);
        }
        let head = &body[..body.len() - val.len()];
        if val.is_empty() || head.is_empty() || (key.is_empty() && rest.ends_with(':')) {
            out.push_str(line);
        } else {
            out.push_str(head);
            out.push_str(&value(val));
            out.push_str(ending);
        }
    }
    out
}

pub fn parse(yaml: &str, warnings: &mut Vec<String>) -> Metadata {
    let mut meta = Metadata::default();
    let parsed = serde_yaml_ng::from_str::<Value>(yaml).or_else(|first| {
        let fixed = quote_reserved(yaml);
        if fixed == yaml { Err(first) } else { serde_yaml_ng::from_str(&fixed).map_err(|_| first) }
    });
    let map = match parsed {
        Ok(Value::Mapping(map)) => map,
        Ok(Value::Null) => return meta,
        Ok(_) => {
            warnings.push("front matter is not a list of properties; ignored".into());
            return meta;
        }
        Err(error) => {
            warnings.push(format!("front matter is not valid YAML; ignored ({error})"));
            return meta;
        }
    };
    for (key, value) in &map {
        let Some(key) = key.as_str() else { continue };
        let text = || scalar(value).filter(|s| !s.is_empty());
        match key.to_ascii_lowercase().replace('_', "-").as_str() {
            "title" => meta.title = text(),
            "subtitle" => meta.subtitle = text(),
            "author" | "authors" => {
                meta.authors = match value {
                    Value::Sequence(items) => items.iter().filter_map(scalar).collect(),
                    _ => text().into_iter().collect(),
                }
            }
            "date" => meta.date = text(),
            "header" => meta.header = running(value),
            "footer" => meta.footer = running(value),
            "page-numbers" => meta.page_numbers = boolean(value).unwrap_or(true),
            "toc" => meta.toc = boolean(value).unwrap_or(false),
            "strict-line-breaks" => meta.strict_line_breaks = boolean(value).unwrap_or(false),
            // Other Obsidian properties (tags, aliases, ...) are not printed.
            _ => {}
        }
    }
    meta
}
