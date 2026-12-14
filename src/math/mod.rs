//! LaTeX (MathJax-style) math -> Typst math.
//!
//! `lexer`        text -> tokens
//! `macros`       \newcommand and friends
//! `parser`       commands and structure
//! `environments` matrices, cases, aligned
//! `symbols`      command -> character tables
//! `emit`         Typst syntax helpers

mod emit;
mod environments;
mod lexer;
mod macros;
mod parser;
mod symbols;

#[derive(Debug, Default)]
pub struct Converter {
    macros: macros::Macros,
}

impl Converter {
    /// Convert one equation into Typst markup. `Ok("")` means there is
    /// nothing to print (for example a block holding only `\newcommand`s).
    pub fn convert(&mut self, latex: &str, display: bool) -> Result<String, String> {
        let tokens = self.macros.expand(lexer::tokenize(latex))?;
        let mut parser = parser::Parser::new(tokens);
        let body = parser.equation()?;
        let body = body.trim();
        if body.is_empty() {
            return Ok(String::new());
        }
        Ok(match (display, parser.tag) {
            (_, Some(tag)) if display => format!(
                "#math.equation(block: true, numbering: _ => {}, $ {body} $);",
                emit::string(&tag)
            ),
            (true, _) => format!("$ {body} $"),
            (false, _) => format!("${body}$"),
        })
    }
}
