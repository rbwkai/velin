//! Small helpers that write Typst math syntax.

/// A Typst string literal.
pub fn string(text: &str) -> String {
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

/// A piece of math as a Typst value, usable as a function argument.
/// (No inner padding: `$ x $` would mean block math.)
pub fn value(math: &str) -> String {
    let body = math.trim();
    if body.is_empty() { "[]".into() } else { format!("${body}$") }
}

/// One literal character in math mode.
pub fn symbol(c: char) -> String {
    match c {
        // Characters with a syntactic meaning in Typst math. Escaping brackets
        // also stops Typst from auto-sizing them (LaTeX only does that for
        // `\left ... \right`).
        '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | '/' | '_' | '^' | '&' | '$' | '#' | '"'
        | '\\' | '|' | '`' | '@' | '√' | '∛' | '∜' => format!("\\{c}"),
        '~' => "space.nobreak".into(),
        '\'' => "′".into(),
        c => c.to_string(),
    }
}

/// `#func(a, b)` call embedded in math mode. The `;` ends the expression so
/// that a following `(` or `.` is not taken as part of it.
pub fn call(func: &str, args: &[String]) -> String {
    format!("#{func}({});", args.join(", "))
}

pub fn space(em: f32) -> String {
    format!("#h({em}em);")
}

/// Upright text inside math.
pub fn text(content: &str) -> String {
    format!("#{};", string(content))
}

/// Join math items. A space keeps letters apart (`a b`, not the identifier
/// `ab`). Next to `#...;` code none is needed, and next to text it would show
/// up as a gap.
pub fn join(items: &[String]) -> String {
    let mut out = String::new();
    for item in items {
        if item.is_empty() {
            continue;
        }
        if !out.is_empty() && !out.ends_with(';') && !item.starts_with('#') {
            out.push(' ');
        }
        out.push_str(item);
    }
    out
}
