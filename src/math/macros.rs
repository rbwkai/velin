//! `\newcommand`, `\renewcommand`, `\def` and `\DeclareMathOperator`.
//! A definition applies to every equation after it in the document.

use std::collections::HashMap;

use super::lexer::{Token, detokenize};

#[derive(Debug, Clone)]
struct Macro {
    params: usize,
    body: Vec<Token>,
}

#[derive(Debug, Default)]
pub struct Macros {
    table: HashMap<String, Macro>,
}

/// Guards against `\newcommand{\a}{\a}` looping forever.
const MAX_EXPANSIONS: usize = 2000;

/// Read one argument: a `{group}` or a single token. Returns it and the index
/// after it.
fn argument(tokens: &[Token], mut i: usize) -> Option<(Vec<Token>, usize)> {
    while tokens.get(i) == Some(&Token::Space) {
        i += 1;
    }
    match tokens.get(i)? {
        Token::Open => {
            let start = i + 1;
            let mut depth = 0;
            for (j, token) in tokens.iter().enumerate().skip(i) {
                match token {
                    Token::Open => depth += 1,
                    Token::Close => {
                        depth -= 1;
                        if depth == 0 {
                            return Some((tokens[start..j].to_vec(), j + 1));
                        }
                    }
                    _ => {}
                }
            }
            None
        }
        token => Some((vec![token.clone()], i + 1)),
    }
}

fn command_name(tokens: &[Token]) -> Option<String> {
    tokens.iter().find_map(|t| match t {
        Token::Command(name) => Some(name.clone()),
        _ => None,
    })
}

impl Macros {
    /// Record definitions found in `tokens` and expand all macro uses.
    pub fn expand(&mut self, tokens: Vec<Token>) -> Result<Vec<Token>, String> {
        let mut tokens = tokens;
        let mut out = Vec::with_capacity(tokens.len());
        let mut i = 0;
        let mut expansions = 0;
        while i < tokens.len() {
            let Token::Command(name) = &tokens[i] else {
                out.push(tokens[i].clone());
                i += 1;
                continue;
            };
            match name.as_str() {
                "newcommand" | "renewcommand" | "providecommand" | "def" => {
                    i = self.define(&tokens, i).ok_or_else(|| format!("malformed \\{name}"))?;
                }
                "DeclareMathOperator" | "DeclareMathOperator*" => {
                    let operator =
                        if name.ends_with('*') { "operatorname*" } else { "operatorname" };
                    let (target, next) = argument(&tokens, i + 1).ok_or("malformed operator")?;
                    let (text, next) = argument(&tokens, next).ok_or("malformed operator")?;
                    let target = command_name(&target).ok_or("malformed operator")?;
                    let mut body = vec![Token::Command(operator.into()), Token::Open];
                    body.extend(text);
                    body.push(Token::Close);
                    self.table.insert(target, Macro { params: 0, body });
                    i = next;
                }
                _ => {
                    let Some(definition) = self.table.get(name).cloned() else {
                        out.push(tokens[i].clone());
                        i += 1;
                        continue;
                    };
                    expansions += 1;
                    if expansions > MAX_EXPANSIONS || tokens.len() > 100_000 {
                        return Err(format!("\\{name} expands forever"));
                    }
                    let mut next = i + 1;
                    let mut args = Vec::new();
                    for _ in 0..definition.params {
                        let (arg, after) = argument(&tokens, next)
                            .ok_or_else(|| format!("\\{name} is missing an argument"))?;
                        args.push(arg);
                        next = after;
                    }
                    let replacement = substitute(&definition.body, &args);
                    tokens.splice(i..next, replacement);
                }
            }
        }
        Ok(out)
    }

    /// Parse a definition starting at `i`; returns the index after it.
    fn define(&mut self, tokens: &[Token], i: usize) -> Option<usize> {
        let (target, mut next) = argument(tokens, i + 1)?;
        let name = command_name(&target)?;
        let mut params = 0;
        // `[n]` (newcommand) or `#1#2` (def)
        while let Some(token) = tokens.get(next) {
            match token {
                Token::Char('[') => {
                    let end = next + tokens[next..].iter().position(|t| *t == Token::Char(']'))?;
                    params = detokenize(&tokens[next + 1..end]).trim().parse().unwrap_or(0);
                    next = end + 1;
                }
                Token::Char('#') => {
                    params += 1;
                    next += 2;
                }
                Token::Space => next += 1,
                _ => break,
            }
        }
        let (body, next) = argument(tokens, next)?;
        self.table.insert(name, Macro { params: params.min(9), body });
        Some(next)
    }
}

/// Replace `#1`, `#2`, ... in a macro body with the arguments.
fn substitute(body: &[Token], args: &[Vec<Token>]) -> Vec<Token> {
    let mut out = vec![Token::Open];
    let mut i = 0;
    while i < body.len() {
        if body[i] == Token::Char('#')
            && let Some(Token::Char(digit)) = body.get(i + 1)
            && let Some(n) = digit.to_digit(10)
            && let Some(arg) = args.get((n as usize).wrapping_sub(1))
        {
            out.push(Token::Open);
            out.extend(arg.iter().cloned());
            out.push(Token::Close);
            i += 2;
            continue;
        }
        out.push(body[i].clone());
        i += 1;
    }
    out.push(Token::Close);
    // A macro standing for an operator should not be wrapped in braces.
    if matches!(out.get(1), Some(Token::Command(c)) if c.starts_with("operatorname")) {
        out.pop();
        out.remove(0);
    }
    out
}
