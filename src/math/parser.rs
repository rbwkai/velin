//! Recursive-descent parser: LaTeX math tokens -> Typst math syntax.
//!
//! To support a new command, add a match arm in `Parser::command`. Plain
//! symbols belong in `symbols.rs` instead.

use super::emit::{call, join, space, string, symbol, text, value};
use super::environments::{self, Rows};
use super::lexer::{Token, detokenize};
use super::symbols::*;

const MAX_DEPTH: usize = 150;

/// What ends the sequence currently being parsed.
#[derive(Clone, Copy, PartialEq)]
enum Until {
    End,
    CloseBrace,
    CloseBracket,
    EndEnvironment,
    Right,
}

type Parsed = Result<String, String>;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    /// Text of a `\tag{...}`, printed at the right margin.
    pub tag: Option<String>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0, depth: 0, tag: None }
    }

    /// Parse the whole equation.
    pub fn equation(&mut self) -> Parsed {
        let (rows, _) = self.grid(Until::End)?;
        Ok(environments::lines(&rows))
    }

    // ---- token helpers ---------------------------------------------------

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        token
    }

    fn skip_spaces(&mut self) {
        while self.peek() == Some(&Token::Space) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, token: &Token) -> bool {
        self.skip_spaces();
        let found = self.peek() == Some(token);
        if found {
            self.pos += 1;
        }
        found
    }

    /// The tokens of a `{...}` argument (or a single token), unparsed.
    fn raw_argument(&mut self) -> Result<Vec<Token>, String> {
        self.skip_spaces();
        match self.next() {
            Some(Token::Open) => {
                let start = self.pos;
                let mut depth = 1;
                while let Some(token) = self.next() {
                    match token {
                        Token::Open => depth += 1,
                        Token::Close => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        return Ok(self.tokens[start..self.pos - 1].to_vec());
                    }
                }
                Err("missing }".into())
            }
            Some(token) => Ok(vec![token]),
            None => Err("missing argument".into()),
        }
    }

    fn raw_string(&mut self) -> Result<String, String> {
        Ok(detokenize(&self.raw_argument()?).trim().to_string())
    }

    // ---- structure -------------------------------------------------------

    /// Rows and cells (split at `\\` and `&`) up to `until`. Also returns the
    /// row indexes that have an `\hline` above them.
    fn grid(&mut self, until: Until) -> Result<(Rows, Vec<usize>), String> {
        // Every nested construct passes through here or through `atom`.
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("math is nested too deeply".into());
        }
        let mut rows: Rows = vec![Vec::new()];
        let mut rules = Vec::new();
        loop {
            let cell = self.sequence(until, &mut rules, rows.len() - 1)?;
            rows.last_mut().expect("never empty").push(cell);
            match self.peek() {
                Some(Token::Align) => {
                    self.pos += 1;
                }
                Some(Token::Command(c)) if c == "\\" || c == "cr" => {
                    self.pos += 1;
                    self.skip_line_gap();
                    rows.push(Vec::new());
                }
                _ => break,
            }
        }
        // A trailing `\\` does not start a new line.
        if rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(String::is_empty)) {
            rows.pop();
        }
        self.depth -= 1;
        Ok((rows, rules))
    }

    /// Skip the optional `[4pt]` after `\\`.
    fn skip_line_gap(&mut self) {
        if self.peek() == Some(&Token::Char('['))
            && let Some(end) = self.tokens[self.pos..].iter().position(|t| *t == Token::Char(']'))
        {
            let inner = detokenize(&self.tokens[self.pos + 1..self.pos + end]);
            if inner.ends_with("pt") || inner.ends_with("em") || inner.ends_with("ex") {
                self.pos += end + 1;
            }
        }
    }

    /// Atoms (with their scripts) until a cell or group boundary.
    fn sequence(&mut self, until: Until, rules: &mut Vec<usize>, row: usize) -> Parsed {
        let mut items: Vec<String> = Vec::new();
        loop {
            self.skip_spaces();
            let Some(token) = self.peek() else {
                return match until {
                    Until::End => Ok(join(&items)),
                    Until::CloseBrace => Err("missing }".into()),
                    Until::CloseBracket => Err("missing ]".into()),
                    Until::EndEnvironment => Err("missing \\end".into()),
                    Until::Right => Err("\\left without \\right".into()),
                };
            };
            match token {
                Token::Align => break,
                Token::Close if until == Until::CloseBrace => break,
                Token::Close => return Err("unexpected }".into()),
                Token::Char(']') if until == Until::CloseBracket => break,
                Token::Command(c) if c == "\\" || c == "cr" => break,
                Token::Command(c) if c == "end" && until == Until::EndEnvironment => break,
                Token::Command(c) if c == "right" && until == Until::Right => break,
                Token::Command(c) if c == "hline" || c == "hdashline" => {
                    rules.push(row);
                    self.pos += 1;
                }
                // Switches that apply to the rest of the group.
                Token::Command(c) if switch(c).is_some() || c == "color" => {
                    let name = c.clone();
                    self.pos += 1;
                    let wrap = match switch(&name) {
                        Some(function) => function.to_string(),
                        None => {
                            let color = color(&self.raw_string()?)?;
                            format!("text.with(fill: {color})")
                        }
                    };
                    let rest = self.sequence(until, rules, row)?;
                    items.push(call(&wrap, &[value(&rest)]));
                    break;
                }
                // TeX infix fractions: `{a \over b}`.
                Token::Command(c) if matches!(c.as_str(), "over" | "choose" | "atop") => {
                    let name = c.clone();
                    self.pos += 1;
                    let numerator = value(&join(&items));
                    let denominator = value(&self.sequence(until, rules, row)?);
                    let args = [numerator, denominator];
                    return Ok(match name.as_str() {
                        "over" => call("math.frac", &args),
                        "choose" => call("math.binom", &args),
                        _ => call(
                            "math.vec",
                            &["delim: none".into(), args[0].clone(), args[1].clone()],
                        ),
                    });
                }
                Token::Sup | Token::Sub => {
                    let item = self.scripts("#none;".into())?;
                    items.push(item);
                }
                Token::Char('\'') => {
                    let item = self.scripts("#none;".into())?;
                    items.push(item);
                }
                _ => {
                    let atom = self.atom()?;
                    let item = self.scripts(atom)?;
                    items.push(item);
                }
            }
        }
        Ok(join(&items))
    }

    /// Attach any `^`, `_`, `'`, `\limits` that follow `base`.
    fn scripts(&mut self, mut base: String) -> Parsed {
        let (mut top, mut bottom, mut primes) = (None::<String>, None::<String>, 0);
        loop {
            let save = self.pos;
            self.skip_spaces();
            match self.peek() {
                Some(Token::Sup) => {
                    self.pos += 1;
                    let argument = self.argument()?;
                    match &mut top {
                        Some(t) => *t = join(&[t.clone(), argument]),
                        None => top = Some(argument),
                    }
                }
                Some(Token::Sub) => {
                    self.pos += 1;
                    if bottom.is_some() {
                        return Err("double subscript".into());
                    }
                    bottom = Some(self.argument()?);
                }
                Some(Token::Char('\'')) => {
                    self.pos += 1;
                    primes += 1;
                }
                Some(Token::Command(c)) if c == "limits" => {
                    self.pos += 1;
                    base = call("math.limits", &[value(&base)]);
                }
                Some(Token::Command(c)) if c == "nolimits" => {
                    self.pos += 1;
                    base = call("math.scripts", &[value(&base)]);
                }
                _ => {
                    self.pos = save;
                    break;
                }
            }
        }
        if top.is_none() && bottom.is_none() && primes == 0 {
            return Ok(base);
        }
        let mut args = vec![value(&base)];
        if let Some(top) = top {
            args.push(format!("t: {}", value(&top)));
        }
        if let Some(bottom) = bottom {
            args.push(format!("b: {}", value(&bottom)));
        }
        if primes > 0 {
            args.push(format!("tr: math.primes({primes})"));
        }
        Ok(call("math.attach", &args))
    }

    /// A command argument: `{group}` or one single token.
    fn argument(&mut self) -> Parsed {
        self.skip_spaces();
        match self.peek() {
            Some(Token::Open) => {
                self.pos += 1;
                self.group()
            }
            Some(Token::Char(c)) if *c != '|' => {
                let c = *c;
                self.pos += 1;
                Ok(symbol(c))
            }
            Some(Token::Char(_)) => self.atom(),
            Some(Token::Command(_)) => self.atom(),
            _ => Err("missing argument".into()),
        }
    }

    /// The inside of `{...}`; the `{` has been consumed.
    fn group(&mut self) -> Parsed {
        let (rows, _) = self.grid(Until::CloseBrace)?;
        if !self.eat(&Token::Close) {
            return Err("missing }".into());
        }
        Ok(environments::lines(&rows))
    }

    fn atom(&mut self) -> Parsed {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("math is nested too deeply".into());
        }
        let result = match self.next() {
            Some(Token::Open) => {
                let inner = self.group()?;
                // `{,}` or `{=}` loses its special spacing, as in TeX.
                let mut chars = inner.chars().filter(|&c| c != '\\');
                match (chars.next(), chars.next()) {
                    (Some(c), None) if !c.is_alphanumeric() => {
                        Ok(call("math.class", &[string("normal"), value(&inner)]))
                    }
                    _ => Ok(inner),
                }
            }
            Some(Token::Char(c)) if c.is_ascii_digit() => Ok(self.number(c)),
            // LaTeX treats a bare bar as an ordinary symbol: `|x|` is tight.
            Some(Token::Char('|')) => Ok(bar("\\|")),
            Some(Token::Char(c)) => Ok(symbol(c)),
            Some(Token::Command(name)) => self.command(&name),
            Some(other) => Err(format!("unexpected {}", detokenize(&[other]))),
            None => Err("unexpected end of equation".into()),
        };
        self.depth -= 1;
        result
    }

    fn number(&mut self, first: char) -> String {
        let mut number = String::from(first);
        loop {
            match (self.peek(), self.tokens.get(self.pos + 1)) {
                (Some(Token::Char(c)), _) if c.is_ascii_digit() => number.push(*c),
                (Some(Token::Char('.')), Some(Token::Char(d))) if d.is_ascii_digit() => {
                    number.push('.');
                }
                _ => return number,
            }
            self.pos += 1;
        }
    }

    // ---- commands --------------------------------------------------------

    fn command(&mut self, name: &str) -> Parsed {
        if let Some(s) = lookup(SYMBOLS, name) {
            return Ok(s.chars().map(symbol).collect());
        }
        if let Some(s) = lookup(DELIMITERS, name) {
            return Ok(match s {
                "|" | "‖" => bar(&s.chars().map(symbol).collect::<String>()),
                _ => s.chars().map(symbol).collect(),
            });
        }
        if let Some(&(_, printed, limits)) = OPERATORS.iter().find(|o| o.0 == name) {
            return Ok(operator(printed, limits));
        }
        if let Some(&(_, em)) = SPACES.iter().find(|s| s.0 == name) {
            return Ok(space(em));
        }
        if IGNORED.contains(&name) {
            return Ok(String::new());
        }
        if let Some(&(_, accent)) = ACCENTS.iter().find(|a| a.0 == name) {
            let base = self.argument()?;
            return Ok(call("math.accent", &[value(&base), string(&accent.to_string())]));
        }
        if let Some(function) = lookup(FONTS, name) {
            let body = self.argument()?;
            return Ok(call(function, &[value(&body)]));
        }

        match name {
            "#" | "%" | "&" | "$" | "_" => Ok(symbol(name.chars().next().expect("one char"))),
            "{" | "}" => Ok(format!("\\{name}")),

            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let args = [value(&self.argument()?), value(&self.argument()?)];
                let fraction = call("math.frac", &args);
                Ok(match name {
                    "dfrac" | "cfrac" => call("math.display", &[value(&fraction)]),
                    "tfrac" => call("math.inline", &[value(&fraction)]),
                    _ => fraction,
                })
            }
            "binom" | "dbinom" | "tbinom" => {
                let args = [value(&self.argument()?), value(&self.argument()?)];
                let binomial = call("math.binom", &args);
                Ok(match name {
                    "dbinom" => call("math.display", &[value(&binomial)]),
                    "tbinom" => call("math.inline", &[value(&binomial)]),
                    _ => binomial,
                })
            }
            "sqrt" => {
                let index = if self.eat(&Token::Char('[')) {
                    let index = self.sequence(Until::CloseBracket, &mut Vec::new(), 0)?;
                    self.pos += 1;
                    Some(index)
                } else {
                    None
                };
                let body = value(&self.argument()?);
                Ok(match index {
                    Some(i) => call("math.root", &[value(&i), body]),
                    None => call("math.sqrt", &[body]),
                })
            }

            "left" => self.left_right(),
            "right" => Err("\\right without \\left".into()),
            "middle" => {
                let delimiter = self.delimiter()?;
                // Classed "normal" so it has no extra space around it, as in TeX.
                let middle = call("math.mid", &[value(&delimiter)]);
                Ok(call("math.class", &[string("normal"), value(&middle)]))
            }
            "big" | "bigl" | "bigr" | "bigm" => self.sized(1.2),
            "Big" | "Bigl" | "Bigr" | "Bigm" => self.sized(1.8),
            "bigg" | "biggl" | "biggr" | "biggm" => self.sized(2.4),
            "Bigg" | "Biggl" | "Biggr" | "Biggm" => self.sized(3.0),

            "text" | "textrm" | "textnormal" | "textup" | "mbox" | "hbox" => self.text_run(None),
            "textbf" => self.text_run(Some("weight: \"bold\"")),
            "textit" | "emph" | "textsl" => self.text_run(Some("style: \"italic\"")),
            "textsc" => {
                let words = detokenize(&self.raw_argument()?);
                Ok(call("smallcaps", &[string(&words)]))
            }
            "texttt" => self.text_run(Some("font: \"IBM Plex Mono\", size: 0.85em")),
            "textsf" => self.text_run(None),
            "mathsf" => {
                let body = value(&self.argument()?);
                Ok(call("math.sans", &[value(&call("math.upright", &[body]))]))
            }
            "mathbf" => {
                let body = value(&self.argument()?);
                Ok(call("math.bold", &[value(&call("math.upright", &[body]))]))
            }

            "operatorname" | "operatorname*" => {
                let words = detokenize(&self.raw_argument()?)
                    .replace("\\,", "\u{2009}")
                    .replace("\\ ", " ")
                    .replace(['{', '}', '\\'], "");
                Ok(operator(words.trim(), name.ends_with('*')))
            }
            "mathop" => {
                let body = value(&self.argument()?);
                Ok(call("math.op", &[body, "limits: true".into()]))
            }
            "mathbin" => self.classed("binary"),
            "mathrel" => self.classed("relation"),
            "mathord" => self.classed("normal"),
            "mathopen" => self.classed("opening"),
            "mathclose" => self.classed("closing"),
            "mathpunct" => self.classed("punctuation"),

            "implies" => Ok(join(&[space(0.2778), "⟹".into(), space(0.2778)])),
            "impliedby" => Ok(join(&[space(0.2778), "⟸".into(), space(0.2778)])),
            "iff" => Ok(join(&[space(0.2778), "⟺".into(), space(0.2778)])),
            "bmod" => Ok(join(&[space(0.22), operator("mod", false), space(0.22)])),
            "mod" => Ok(join(&[space(1.0), operator("mod", false), space(0.33)])),
            "pmod" => {
                let n = self.argument()?;
                Ok(join(&[
                    space(1.0),
                    "\\(".into(),
                    operator("mod", false),
                    space(0.33),
                    n,
                    "\\)".into(),
                ]))
            }

            "overline" | "widebar" => self.wrapped("math.overline"),
            "underline" => self.wrapped("math.underline"),
            "overbrace" => self.braced("math.overbrace", Token::Sup),
            "underbrace" => self.braced("math.underbrace", Token::Sub),
            "overbracket" => self.braced("math.overbracket", Token::Sup),
            "underbracket" => self.braced("math.underbracket", Token::Sub),
            "overset" | "stackrel" => self.stacked("t"),
            "underset" => self.stacked("b"),
            "xrightarrow" => self.long_arrow("→"),
            "xleftarrow" => self.long_arrow("←"),
            "xRightarrow" => self.long_arrow("⇒"),
            "xLeftarrow" => self.long_arrow("⇐"),
            "xleftrightarrow" => self.long_arrow("↔"),
            "xmapsto" => self.long_arrow("↦"),

            "not" => {
                let target = self.argument()?;
                Ok(match target.as_str() {
                    "=" => "≠".into(),
                    "∈" => "∉".into(),
                    "≡" => "≢".into(),
                    "⊂" => "⊄".into(),
                    "⊆" => "⊈".into(),
                    "∃" => "∄".into(),
                    "<" => "≮".into(),
                    ">" => "≯".into(),
                    "∼" => "≁".into(),
                    "≈" => "≉".into(),
                    "\\|" | "∣" => "∤".into(),
                    // Combine the slash with a single symbol; strike through
                    // anything longer.
                    other if other.chars().filter(|&c| c != '\\').count() == 1 => {
                        format!("{other}\u{0338}")
                    }
                    other => call("math.cancel", &[value(other)]),
                })
            }
            "cancel" => self.wrapped("math.cancel"),
            "bcancel" => self.wrapped("math.cancel.with(inverted: true)"),
            "xcancel" => self.wrapped("math.cancel.with(cross: true)"),
            "boxed" | "fbox" => {
                let body = if name == "fbox" {
                    self.text_run(None)?
                } else {
                    call("math.display", &[value(&self.argument()?)])
                };
                Ok(call(
                    "box",
                    &[
                        "stroke: 0.5pt".into(),
                        "inset: (x: 0.35em)".into(),
                        "outset: (y: 0.4em)".into(),
                        value(&body),
                    ],
                ))
            }
            "textcolor" => {
                let color = color(&self.raw_string()?)?;
                let body = self.argument()?;
                Ok(call("text", &[format!("fill: {color}"), value(&body)]))
            }
            "phantom" | "hphantom" | "vphantom" => self.wrapped("hide"),
            "mathnormal" | "smash" | "mathllap" | "mathrlap" | "mathclap" => self.argument(),
            // MathJax package loading: nothing to do.
            "require" => {
                self.raw_argument()?;
                Ok(String::new())
            }
            "substack" => {
                self.skip_spaces();
                if !self.eat(&Token::Open) {
                    return Err("\\substack needs {...}".into());
                }
                let (rows, _) = self.grid(Until::CloseBrace)?;
                self.pos += 1;
                let mut args = vec!["delim: none".to_string(), "row-gap: 0.2em".to_string()];
                for row in rows {
                    let line = call("math.script", &[value(&row.join(" & "))]);
                    args.push(format!("({},)", value(&line)));
                }
                Ok(call("math.mat", &args))
            }

            "hspace" | "hspace*" | "kern" | "mkern" | "mskip" | "hskip" => self.dimension(),

            "begin" => self.environment(),
            "end" => Err("\\end without \\begin".into()),

            "tag" | "tag*" => {
                let tag = self.raw_string()?;
                self.tag = Some(if name == "tag" { format!("({tag})") } else { tag });
                Ok(String::new())
            }
            "label" => {
                self.raw_argument()?;
                Ok(String::new())
            }
            "ref" | "eqref" => Ok(text(&format!("({})", self.raw_string()?))),

            _ => Err(format!("unknown command \\{name}")),
        }
    }

    fn wrapped(&mut self, function: &str) -> Parsed {
        let body = self.argument()?;
        Ok(call(function, &[value(&body)]))
    }

    fn classed(&mut self, class: &str) -> Parsed {
        let body = self.argument()?;
        Ok(call("math.class", &[string(class), value(&body)]))
    }

    /// `\overbrace{x}^{label}`: the script becomes the brace's label.
    fn braced(&mut self, function: &str, script: Token) -> Parsed {
        let mut args = vec![value(&self.argument()?)];
        if self.eat(&script) {
            args.push(value(&self.argument()?));
        }
        Ok(call(function, &args))
    }

    fn stacked(&mut self, side: &str) -> Parsed {
        let label = self.argument()?;
        let base = self.argument()?;
        let base = call("math.limits", &[value(&base)]);
        Ok(call("math.attach", &[value(&base), format!("{side}: {}", value(&label))]))
    }

    fn long_arrow(&mut self, arrow: &str) -> Parsed {
        let below = if self.eat(&Token::Char('[')) {
            let below = self.sequence(Until::CloseBracket, &mut Vec::new(), 0)?;
            self.pos += 1;
            Some(below)
        } else {
            None
        };
        let above = self.argument()?;
        let stretched = call("math.stretch", &[value(arrow), "size: 100% + 1.2em".into()]);
        let base = call("math.limits", &[value(&stretched)]);
        let mut args = vec![value(&base), format!("t: {}", value(&above))];
        if let Some(below) = below {
            args.push(format!("b: {}", value(&below)));
        }
        Ok(call("math.attach", &args))
    }

    /// The delimiter after `\left`, `\big`, ... Empty for `.`.
    fn delimiter(&mut self) -> Parsed {
        self.skip_spaces();
        match self.next() {
            Some(Token::Char('.')) => Ok(String::new()),
            Some(Token::Char('<')) => Ok("⟨".into()),
            Some(Token::Char('>')) => Ok("⟩".into()),
            Some(Token::Char(c)) => Ok(symbol(c)),
            Some(Token::Command(name)) => lookup(DELIMITERS, &name)
                .or_else(|| lookup(SYMBOLS, &name))
                .map(|s| s.chars().map(symbol).collect())
                .ok_or_else(|| format!("\\{name} is not a delimiter")),
            _ => Err("missing delimiter".into()),
        }
    }

    fn sized(&mut self, em: f32) -> Parsed {
        let delimiter = self.delimiter()?;
        if delimiter.is_empty() {
            return Ok(String::new());
        }
        Ok(call("math.lr", &[format!("size: {em}em"), value(&delimiter)]))
    }

    fn left_right(&mut self) -> Parsed {
        let open = self.delimiter()?;
        let (rows, _) = self.grid(Until::Right)?;
        let inner = environments::lines(&rows);
        if !matches!(self.next(), Some(Token::Command(c)) if c == "right") {
            return Err("\\left without \\right".into());
        }
        let close = self.delimiter()?;
        let side = |d: String| if d.is_empty() { "#h(0em);".to_string() } else { d };
        let body = join(&[side(open), inner, side(close)]);
        Ok(call("math.lr", &[value(&body)]))
    }

    /// `\text{...}`: keeps spaces and allows `$math$` inside.
    fn text_run(&mut self, style: Option<&str>) -> Parsed {
        let tokens = self.raw_argument()?;
        let mut items = Vec::new();
        let mut words = String::new();
        let mut math: Option<Vec<Token>> = None;
        let flush = |words: &mut String, items: &mut Vec<String>| {
            if !words.is_empty() {
                items.push(match style {
                    Some(style) => call("text", &[style.to_string(), string(words)]),
                    None => text(words),
                });
                words.clear();
            }
        };
        for token in tokens {
            if token == Token::Char('$') {
                match math.take() {
                    Some(inner) => {
                        let mut parser = Parser::new(inner);
                        parser.depth = self.depth;
                        items.push(parser.equation()?);
                    }
                    None => {
                        flush(&mut words, &mut items);
                        math = Some(Vec::new());
                    }
                }
                continue;
            }
            if let Some(inner) = &mut math {
                inner.push(token);
                continue;
            }
            match token {
                Token::Char('~') => words.push('\u{a0}'),
                Token::Char(c) => words.push(c),
                Token::Space => words.push(' '),
                Token::Sup => words.push('^'),
                Token::Sub => words.push('_'),
                Token::Align => words.push('&'),
                Token::Open | Token::Close => {}
                // `\{`, `\%`, `\ ` and so on; font commands are dropped.
                Token::Command(c) => {
                    if c.chars().all(|c| !c.is_ascii_alphabetic()) {
                        words.push_str(&c);
                    }
                }
            }
        }
        flush(&mut words, &mut items);
        Ok(join(&items))
    }

    /// `\hspace{1em}` or `\kern1em`.
    fn dimension(&mut self) -> Parsed {
        self.skip_spaces();
        let source = if self.peek() == Some(&Token::Open) {
            self.raw_string()?
        } else {
            let mut source = String::new();
            while let Some(Token::Char(c)) = self.peek() {
                let c = *c;
                source.push(c);
                self.pos += 1;
                if ["em", "ex", "pt", "mu", "cm", "mm"].iter().any(|u| source.ends_with(u)) {
                    break;
                }
            }
            source
        };
        let split = source.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(source.len());
        let number: f32 = source[..split].trim().parse().map_err(|_| "bad length".to_string())?;
        let em = match &source[split..] {
            "mu" => number / 18.0,
            "ex" => number * 0.43,
            "pt" => number / 11.0,
            "cm" => number * 2.6,
            "mm" => number * 0.26,
            _ => number,
        };
        Ok(space(em.clamp(-20.0, 20.0)))
    }

    fn environment(&mut self) -> Parsed {
        // Is this `\begin` the first thing in the equation?
        let begin = self.pos - 1;
        let leading = self.tokens[..begin].iter().all(|t| *t == Token::Space);
        let name = self.raw_string()?;
        if !environments::is_known(&name) {
            return Err(format!("unsupported environment {name}"));
        }
        let spec =
            if environments::takes_argument(&name) { self.raw_string()? } else { String::new() };
        // `pmatrix*[r]` style alignment option
        if name.ends_with('*') && self.peek() == Some(&Token::Char('[')) {
            self.pos += 3;
        }
        let (rows, rules) = self.grid(Until::EndEnvironment)?;
        if !matches!(self.next(), Some(Token::Command(c)) if c == "end") {
            return Err(format!("missing \\end{{{name}}}"));
        }
        let end = self.raw_string()?;
        if end != name {
            return Err(format!("\\begin{{{name}}} closed by \\end{{{end}}}"));
        }
        let trailing = self.tokens[self.pos.min(self.tokens.len())..].iter().all(|t| match t {
            Token::Space => true,
            Token::Command(c) => c == "\\",
            _ => false,
        });
        Ok(environments::render(&name, &spec, rows, &rules, leading && trailing))
    }
}

fn bar(symbol: &str) -> String {
    call("math.class", &[string("normal"), value(symbol)])
}

fn operator(printed: &str, limits: bool) -> String {
    let mut args = vec![string(printed)];
    if limits {
        args.push("limits: true".into());
    }
    call("math.op", &args)
}

fn switch(name: &str) -> Option<&'static str> {
    Some(match name {
        "displaystyle" => "math.display",
        "textstyle" => "math.inline",
        "scriptstyle" => "math.script",
        "scriptscriptstyle" => "math.sscript",
        "rm" => "math.upright",
        "bf" => "math.bold",
        "it" => "math.italic",
        "cal" => "math.cal",
        _ => return None,
    })
}

/// A LaTeX colour name or `#rrggbb` as a Typst colour.
fn color(name: &str) -> Parsed {
    let hex = match name.to_ascii_lowercase().as_str() {
        "black" => "000000",
        "white" => "ffffff",
        "red" => "b3261e",
        "blue" => "1f4e9c",
        "green" => "2e7d4f",
        "orange" => "c26a12",
        "purple" | "violet" => "6b3fa0",
        "gray" | "grey" => "6f6f6f",
        "teal" => "0f6e72",
        "cyan" => "0b8fb0",
        "magenta" => "a8216b",
        "yellow" => "b58900",
        "brown" => "7a4a21",
        "maroon" => "7a1f2b",
        "navy" => "14275e",
        "olive" => "6b6b12",
        other => {
            let hex = other.trim_start_matches('#');
            if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Ok(format!("rgb({})", string(hex)));
            }
            return Err(format!("unknown colour {name}"));
        }
    };
    Ok(format!("rgb({})", string(hex)))
}
