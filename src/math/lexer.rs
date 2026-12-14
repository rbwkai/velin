//! Splits LaTeX math source into tokens.

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// `\name` or `\name*` (without the backslash), or a control symbol like `\{`.
    Command(String),
    /// Any single ordinary character.
    Char(char),
    /// `{`
    Open,
    /// `}`
    Close,
    /// `^`
    Sup,
    /// `_`
    Sub,
    /// `&`
    Align,
    /// Run of whitespace. Ignored by math, significant inside `\text{...}`.
    Space,
}

pub fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        let token = match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&n) = chars.peek() {
                    if !n.is_ascii_alphabetic() {
                        break;
                    }
                    name.push(n);
                    chars.next();
                }
                if name.is_empty() {
                    match chars.next() {
                        Some(n) if n.is_whitespace() => name.push(' '),
                        Some(n) => name.push(n),
                        None => continue,
                    }
                } else if chars.peek() == Some(&'*') && STARRED.contains(&name.as_str()) {
                    chars.next();
                    name.push('*');
                }
                Token::Command(name)
            }
            '{' => Token::Open,
            '}' => Token::Close,
            '^' => Token::Sup,
            '_' => Token::Sub,
            '&' => Token::Align,
            // LaTeX comment: skip to the end of the line.
            '%' => {
                for n in chars.by_ref() {
                    if n == '\n' {
                        break;
                    }
                }
                Token::Space
            }
            c if c.is_whitespace() => {
                while chars.peek().is_some_and(|n| n.is_whitespace()) {
                    chars.next();
                }
                Token::Space
            }
            c => Token::Char(c),
        };
        tokens.push(token);
    }
    tokens
}

/// Commands whose trailing `*` is part of the name.
const STARRED: &[&str] = &["operatorname", "tag", "DeclareMathOperator", "hspace"];

/// Turn tokens back into LaTeX text (used for `\begin{name}`, `\tag{..}`, ...).
pub fn detokenize(tokens: &[Token]) -> String {
    let mut out = String::new();
    for token in tokens {
        match token {
            Token::Command(name) => {
                out.push('\\');
                out.push_str(name);
            }
            Token::Char(c) => out.push(*c),
            Token::Open => out.push('{'),
            Token::Close => out.push('}'),
            Token::Sup => out.push('^'),
            Token::Sub => out.push('_'),
            Token::Align => out.push('&'),
            Token::Space => out.push(' '),
        }
    }
    out
}
