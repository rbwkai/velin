//! `\begin{...} ... \end{...}` blocks: matrices, cases, aligned equations.
//!
//! The parser has already split the body into rows and cells; this file only
//! decides how each environment is laid out.

use super::emit::{call, value};

pub type Rows = Vec<Vec<String>>;

/// Environments that only group lines with alignment points.
const ALIGNED: &[&str] = &[
    "aligned",
    "align",
    "align*",
    "split",
    "eqnarray",
    "eqnarray*",
    "alignat",
    "alignat*",
    "alignedat",
    "flalign",
    "flalign*",
];
const GATHERED: &[&str] = &["gathered", "gather", "gather*", "multline", "multline*"];
const PLAIN: &[&str] = &["equation", "equation*", "displaymath", "math"];

pub fn is_known(name: &str) -> bool {
    ALIGNED.contains(&name)
        || GATHERED.contains(&name)
        || PLAIN.contains(&name)
        || matrix_delimiter(name).is_some()
        || matches!(name, "cases" | "dcases" | "rcases" | "array" | "darray" | "subarray")
}

/// Environments that take a `{...}` argument right after `\begin{name}`.
pub fn takes_argument(name: &str) -> bool {
    matches!(name, "array" | "darray" | "subarray" | "alignat" | "alignat*" | "alignedat")
}

fn matrix_delimiter(name: &str) -> Option<&'static str> {
    Some(match name.trim_end_matches('*') {
        "matrix" | "smallmatrix" => "none",
        "pmatrix" => "\"(\"",
        "bmatrix" => "\"[\"",
        "Bmatrix" => "\"{\"",
        "vmatrix" => "\"|\"",
        "Vmatrix" => "\"‖\"",
        _ => return None,
    })
}

/// Rows joined with Typst's `&` alignment and `\` line breaks.
pub fn lines(rows: &Rows) -> String {
    rows.iter().map(|cells| cells.join(" & ")).collect::<Vec<_>>().join(" \\\n")
}

/// `spec` is the column specification of `array`; `rules` are the row indexes
/// that had an `\hline` above them. `top_level` is true when the environment
/// is the whole equation.
pub fn render(name: &str, spec: &str, mut rows: Rows, rules: &[usize], top_level: bool) -> String {
    if PLAIN.contains(&name) {
        return lines(&rows);
    }
    if ALIGNED.contains(&name) || GATHERED.contains(&name) {
        if rows.len() == 1 && rows[0].len() == 1 {
            return rows.remove(0).remove(0);
        }
        if top_level {
            return lines(&rows);
        }
        // Nested inside other math (e.g. after `f(x) =`): stack the lines in a
        // one-column matrix, which keeps the alignment points.
        let args = rows
            .iter()
            .map(|cells| {
                let line = call("math.display", &[value(&cells.join(" & "))]);
                format!("({},)", value(&line))
            })
            .collect::<Vec<_>>();
        let mut all = vec!["delim: none".into(), "row-gap: 0.55em".into()];
        all.extend(args);
        return call("math.mat", &all);
    }
    if matches!(name, "cases" | "dcases" | "rcases") {
        let mut args: Vec<String> = Vec::new();
        if name == "rcases" {
            args.push("reverse: true".into());
        }
        args.push("gap: 0.4em".into());
        for cells in &rows {
            let cells: Vec<String> =
                cells
                    .iter()
                    .map(|c| {
                        if name == "dcases" { call("math.display", &[value(c)]) } else { c.clone() }
                    })
                    .collect();
            args.push(value(&join_cells(&cells)));
        }
        return call("math.cases", &args);
    }
    matrix(name, spec, rows, rules)
}

/// `value & condition` -> alignment point followed by a quad, as in LaTeX.
fn join_cells(cells: &[String]) -> String {
    cells.join(" &#h(1em); ")
}

fn matrix(name: &str, spec: &str, mut rows: Rows, rules: &[usize]) -> String {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    for row in &mut rows {
        row.resize(columns, String::new());
    }

    let is_array = matches!(name, "array" | "darray" | "subarray");
    let delimiter = if is_array { "none" } else { matrix_delimiter(name).unwrap_or("none") };
    let mut args = vec![format!("delim: {delimiter}")];

    if is_array {
        // `{c|c}` -> a vertical line after column 1; `\hline` -> horizontal.
        let mut seen = 0;
        let mut vertical = Vec::new();
        for c in spec.chars() {
            match c {
                'l' | 'c' | 'r' => seen += 1,
                '|' if seen > 0 && seen < columns => vertical.push(seen.to_string()),
                _ => {}
            }
        }
        let horizontal: Vec<String> =
            rules.iter().filter(|&&r| r > 0 && r < rows.len()).map(ToString::to_string).collect();
        if !vertical.is_empty() || !horizontal.is_empty() {
            let list =
                |v: &[String]| format!("({}{})", v.join(", "), if v.len() == 1 { "," } else { "" });
            args.push(format!(
                "augment: (vline: {}, hline: {}, stroke: 0.5pt)",
                list(&vertical),
                list(&horizontal)
            ));
        }
        let aligns: Vec<char> = spec.chars().filter(|c| matches!(c, 'l' | 'c' | 'r')).collect();
        if !aligns.is_empty() && aligns.iter().all(|&a| a == aligns[0]) {
            match aligns[0] {
                'l' => args.push("align: left".into()),
                'r' => args.push("align: right".into()),
                _ => {}
            }
        }
    }
    let small = name == "smallmatrix";
    args.push(format!("column-gap: {}em", if small { 0.45 } else { 0.9 }));
    args.push(format!("row-gap: {}em", if small { 0.15 } else { 0.35 }));

    for row in &rows {
        let cells: Vec<String> = row
            .iter()
            .map(|c| if small { value(&call("math.script", &[value(c)])) } else { value(c) })
            .collect();
        // The trailing comma makes a one-cell row an array, not parentheses.
        args.push(format!("({},)", cells.join(", ")));
    }
    call("math.mat", &args)
}
