//! Runs before the Markdown parser.
//!
//! Math is cut out and replaced by placeholders so Markdown cannot mangle `_`,
//! `*`, `\\` or `|` inside it. Obsidian `%%comments%%` are removed and
//! `![[embeds]]` become ordinary images. Code is left untouched.

pub const OPEN: char = '\u{E000}';
pub const CLOSE: char = '\u{E001}';
/// Marks an image URL that came from an `![[embed]]`.
pub const EMBED_SCHEME: &str = "embed:";

#[derive(Debug, Clone)]
pub struct Math {
    pub latex: String,
    pub display: bool,
    /// Line in the Markdown file, for warnings.
    pub line: usize,
    /// The original text, restored if it turns out to be inside code.
    pub raw: String,
}

#[derive(Debug)]
pub struct Preprocessed {
    pub markdown: String,
    pub math: Vec<Math>,
}

impl Preprocessed {
    /// Put the original text back (for code spans and code blocks).
    pub fn restore(&self, text: &str) -> String {
        split(text)
            .into_iter()
            .map(|piece| match piece {
                Piece::Text(t) => t.to_string(),
                Piece::Math(i) => self.math.get(i).map(|m| m.raw.clone()).unwrap_or_default(),
            })
            .collect()
    }
}

pub enum Piece<'a> {
    Text(&'a str),
    Math(usize),
}

/// Split parser output back into text and math placeholders.
pub fn split(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len_utf8()..];
        let Some(end) = after.find(CLOSE) else { break };
        if start > 0 {
            pieces.push(Piece::Text(&rest[..start]));
        }
        if let Ok(index) = after[..end].parse() {
            pieces.push(Piece::Math(index));
        }
        rest = &after[end + CLOSE.len_utf8()..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest));
    }
    pieces
}

/// `first_line` is the file line on which `source` starts.
pub fn run(source: &str, first_line: usize) -> Preprocessed {
    // The placeholder characters must not occur in the input.
    let source = source.replace([OPEN, CLOSE], "").replace("\r\n", "\n");
    Scanner {
        source: &source,
        pos: 0,
        out: String::with_capacity(source.len()),
        math: Vec::new(),
        line: first_line,
        counted: 0,
    }
    .run()
}

struct Scanner<'a> {
    source: &'a str,
    pos: usize,
    out: String,
    math: Vec<Math>,
    line: usize,
    counted: usize,
}

/// The `> > ` quote markers (and indentation) at the start of a line.
fn quote_depth(line: &str) -> (usize, &str) {
    let mut depth = 0;
    let mut rest = line.trim_start();
    while let Some(after) = rest.strip_prefix('>') {
        depth += 1;
        rest = after.trim_start();
    }
    (depth, rest)
}

fn fence(line: &str) -> Option<(char, usize, &str)> {
    let (_, mut rest) = quote_depth(line);
    // A fence may open right after a list marker: "- ```rust"
    if let Some(after) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")) {
        rest = after.trim_start();
    }
    let c = rest.chars().next().filter(|&c| c == '`' || c == '~')?;
    let length = rest.chars().take_while(|&x| x == c).count();
    let info = &rest[length..];
    (length >= 3 && !(c == '`' && info.contains('`'))).then_some((c, length, info))
}

impl Scanner<'_> {
    fn rest(&self) -> &str {
        &self.source[self.pos..]
    }

    fn current_line_start(&self) -> usize {
        self.source[..self.pos].rfind('\n').map_or(0, |i| i + 1)
    }

    fn current_line(&self) -> &str {
        let start = self.current_line_start();
        let end = self.source[start..].find('\n').map_or(self.source.len(), |i| start + i);
        &self.source[start..end]
    }

    /// File line of the current position.
    fn line_number(&mut self) -> usize {
        self.line += self.source[self.counted..self.pos].matches('\n').count();
        self.counted = self.pos;
        self.line
    }

    fn copy(&mut self, bytes: usize) {
        let end = (self.pos + bytes).min(self.source.len());
        self.out.push_str(&self.source[self.pos..end]);
        self.pos = end;
    }

    fn run(mut self) -> Preprocessed {
        while self.pos < self.source.len() {
            let at_line_start = self.pos == self.current_line_start();
            if (at_line_start && self.fenced_block()) || self.block_id() {
                continue;
            }
            let rest = self.rest();
            if rest.starts_with('\\') {
                let next = rest.chars().nth(1).map_or(0, char::len_utf8);
                self.copy(1 + next);
            } else if rest.starts_with('`') {
                self.code_span();
            } else if ["http://", "https://", "www."].iter().any(|p| rest.starts_with(p)) {
                self.bare_url();
            } else if rest.starts_with("%%") {
                self.comment();
            } else if rest.starts_with("![[") {
                self.embed();
            } else if rest.starts_with("](") {
                self.link_destination();
            } else if rest.starts_with("$$") {
                self.display_math();
            } else if rest.starts_with('$') {
                self.inline_math();
            } else {
                let next = rest.chars().next().map_or(1, char::len_utf8);
                self.copy(next);
            }
        }
        Preprocessed { markdown: self.out, math: self.math }
    }

    /// Copy a fenced code block unchanged.
    fn fenced_block(&mut self) -> bool {
        let Some((c, length, _)) = fence(self.current_line()) else { return false };
        let mut first = true;
        while self.pos < self.source.len() {
            let line = self.current_line();
            let closes = !first
                && fence(line)
                    .is_some_and(|(d, n, info)| d == c && n >= length && info.trim().is_empty());
            let bytes = line.len() + 1;
            self.copy(bytes);
            first = false;
            if closes {
                break;
            }
        }
        true
    }

    fn code_span(&mut self) {
        let ticks = self.rest().chars().take_while(|&c| c == '`').count();
        let body = &self.rest()[ticks..];
        let paragraph = body.find("\n\n").unwrap_or(body.len());
        let mut search = 0;
        while let Some(found) = body[search..paragraph].find('`') {
            let start = search + found;
            let run = body[start..].chars().take_while(|&c| c == '`').count();
            if run == ticks {
                self.copy(ticks + start + run);
                return;
            }
            search = start + run;
        }
        self.copy(ticks);
    }

    fn comment(&mut self) {
        match self.rest()[2..].find("%%") {
            Some(end) => self.pos += end + 4,
            None => self.copy(2),
        }
    }

    /// `![[file.png|300]]` -> `![300](<embed:file.png>)`
    fn embed(&mut self) {
        let body = &self.rest()[3..];
        let Some(end) = body.find("]]").filter(|&e| !body[..e].contains('\n')) else {
            self.copy(3);
            return;
        };
        let inner = body[..end].replace("\\|", "|");
        let (target, option) = inner.split_once('|').unwrap_or((&inner, ""));
        let target = target.trim().replace(['<', '>'], "");
        let option = option.trim().replace(['[', ']'], "");
        self.out.push_str(&format!("![{option}](<{EMBED_SCHEME}{target}>)"));
        self.pos += 3 + end + 2;
    }

    /// `%%` and `$` are ordinary characters inside a URL.
    fn bare_url(&mut self) {
        let rest = self.rest();
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | ')' | ']' | '`' | '|'))
            .unwrap_or(rest.len());
        self.copy(end);
    }

    /// Drop an Obsidian block id: ` ^my-block` at the end of a line.
    fn block_id(&mut self) -> bool {
        let rest = self.rest();
        let at_line_start = self.pos == self.current_line_start();
        let Some(after) = rest
            .strip_prefix(" ^")
            .or_else(|| at_line_start.then(|| rest.strip_prefix('^')).flatten())
        else {
            return false;
        };
        let line = after.split('\n').next().unwrap_or("").trim_end();
        if line.is_empty() || !line.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return false;
        }
        self.pos += rest.len() - after.len() + line.len();
        true
    }

    /// Keep `$` and `%%` inside link URLs literal.
    fn link_destination(&mut self) {
        let mut depth = 0;
        for (i, c) in self.rest().char_indices().skip(1) {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        self.copy(i + 1);
                        return;
                    }
                }
                '\n' => break,
                _ => {}
            }
        }
        self.copy(2);
    }

    /// Position of the next unescaped `$$` in `text`.
    fn closing_display(text: &str) -> Option<usize> {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'$' if bytes.get(i + 1) == Some(&b'$') => return Some(i),
                _ => i += 1,
            }
        }
        None
    }

    fn display_math(&mut self) {
        let Some(end) = Self::closing_display(&self.rest()[2..]) else {
            self.copy(2);
            return;
        };
        let length = end + 4;
        let raw = self.rest()[..length].to_string();
        let (depth, content) = quote_depth(self.current_line());
        let in_table = content.starts_with('|');
        let starts_line = content.starts_with("$$");

        // Inside a quote or callout the continuation lines carry `>` markers.
        let mut latex = raw[2..raw.len() - 2]
            .split('\n')
            .enumerate()
            .map(|(i, line)| {
                let mut line = line;
                for _ in 0..if i == 0 { 0 } else { depth } {
                    if let Some(after) = line.trim_start().strip_prefix('>') {
                        line = after;
                    }
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n");
        if in_table {
            latex = latex.replace("\\|", "|");
        }

        // Do not let a table swallow an equation written right below it.
        if starts_line {
            let before = &self.source[..self.current_line_start()];
            let previous = before.trim_end_matches('\n').rsplit('\n').next().unwrap_or("");
            if before.ends_with('\n')
                && !before.ends_with("\n\n")
                && quote_depth(previous).1.starts_with('|')
            {
                let at = self.out.rfind('\n').map_or(0, |i| i + 1);
                self.out.insert_str(at, &format!("{}\n", "> ".repeat(depth)));
            }
        }
        self.push_math(latex, true, raw);
        self.pos += length;
        // Nor let `---` below an equation turn it into a heading.
        if let Some(next) = self.rest().strip_prefix('\n')
            && (next.starts_with("---") || next.starts_with("==="))
        {
            self.out.push('\n');
        }
    }

    /// `$x$`: no space just inside the dollars, and the closing one is not
    /// followed by a digit, so "$5 and $10" stays text.
    fn inline_math(&mut self) {
        let body = &self.rest()[1..];
        if body.starts_with(char::is_whitespace) {
            self.copy(1);
            return;
        }
        let paragraph = body.find("\n\n").unwrap_or(body.len());
        let bytes = body.as_bytes();
        let mut i = 0;
        while i < paragraph {
            match bytes[i] {
                b'\\' => i += 2,
                // A `$` in prose must not pair with one inside a code span.
                b'`' => break,
                b'$' => {
                    let spaced = i == 0 || bytes[i - 1].is_ascii_whitespace();
                    let digit = bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
                    if !spaced && !digit {
                        let mut latex = body[..i].to_string();
                        if quote_depth(self.current_line()).1.starts_with('|') {
                            latex = latex.replace("\\|", "|");
                        }
                        let raw = self.rest()[..i + 2].to_string();
                        self.push_math(latex, false, raw);
                        self.pos += i + 2;
                        return;
                    }
                    break;
                }
                _ => i += 1,
            }
        }
        self.copy(1);
    }

    fn push_math(&mut self, latex: String, display: bool, raw: String) {
        let line = self.line_number();
        self.out.push_str(&format!("{OPEN}{}{CLOSE}", self.math.len()));
        self.math.push(Math { latex, display, line, raw });
    }
}
