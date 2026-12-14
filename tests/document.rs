//! Whole-document behaviour.

use std::path::Path;

use velin::markdown::{Document, convert};

/// Convert, typeset, and return the document for inspection.
fn build(markdown: &str) -> Document {
    let document = convert(markdown, Path::new("demo"), "test");
    velin::engine::render(document.source.clone(), document.files.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    document
}

/// The generated code after the theme and setup.
fn body(document: &Document) -> &str {
    let setup = document.source.find("#show: book.with(").expect("setup");
    let end = document.source[setup..].find("\n)\n").expect("setup end");
    &document.source[setup + end + 3..]
}

#[test]
fn dollars_in_prose_and_code_are_not_math() {
    let document = build("Costs $5 and $10. `$x$`\n\n```\n$$y$$\n```\n");
    assert!(body(&document).contains("$5 and $10"));
    assert!(body(&document).contains("#raw(\"$x$\")"));
    assert!(body(&document).contains("\"$$y$$\""));
}

#[test]
fn comments_and_block_ids_are_hidden_but_urls_survive() {
    let document = build("Seen %%hidden%% text ^id-1\n\nhttps://a.io/x%%y\n\nafter\n");
    assert!(!body(&document).contains("hidden"));
    assert!(!body(&document).contains("id-1"));
    assert!(body(&document).contains("x%%y"));
    assert!(body(&document).contains("after"));
}

#[test]
fn bad_math_warns_with_the_line_number() {
    let document = build("---\ntitle: T\n---\n\nfine\n\n$\\nope$\n");
    assert_eq!(document.warnings, ["line 7: math: unknown command \\nope"]);
}

#[test]
fn awkward_but_legal_markdown_typesets() {
    build("> <div style=\"page-break-after: always;\"></div>\n");
    build("*<u>$$y$$http://x* -");
    build("[[#missing]] [x](#nowhere) [^undefined] ![](missing.png) ![[Note]]");
    build("A[^1]\n\n[^1]: self [^1]\n");
    build("");
}

#[test]
fn the_demo_has_no_warnings() {
    let source = std::fs::read_to_string("demo/demo.md").unwrap();
    assert!(build(&source).warnings.is_empty());
}

#[test]
fn a_display_equation_before_a_table_keeps_its_full_width() {
    // The short paragraph before a table is kept with it. For an equation that
    // wrapper must span the line, or the equation loses its centring.
    let document = build("Intro:\n\n$$x^2$$\n\n| a |\n| - |\n| b |\n");
    assert!(body(&document).contains("#block(sticky: true, width: 100%)[$ "));
}

/// The metadata of a document, typeset, as the `book` call reads it.
fn setup(markdown: &str) -> String {
    let document = build(markdown);
    let at = document.source.find("#show: book.with(").expect("setup");
    let end = document.source[at..].find("\n)\n").expect("setup end");
    document.source[at..at + end].to_string()
}

#[test]
fn a_leading_at_sign_in_front_matter_is_accepted() {
    // `@` is reserved in YAML; it used to discard the whole front matter.
    let setup = setup("---\ntitle: Notes\nauthor: Muhammad\nfooter: @rbwkai\n---\n\nBody\n");
    assert!(setup.contains("Notes"), "{setup}");
    assert!(setup.contains("Muhammad"), "{setup}");
    assert!(setup.contains("@rbwkai"), "{setup}");
}

#[test]
fn reserved_starts_are_quoted_in_lists_comments_and_flow_lists_only() {
    let setup = setup(
        "---\ntitle: T\nauthors:\n  - Muhammad\n  - @rbwkai\nheader: `code` # note\nfooter: [@a, b]\n---\n\nBody\n",
    );
    assert!(setup.contains("@rbwkai"), "{setup}");
    assert!(setup.contains("code"), "{setup}");
    assert!(!setup.contains("# note"), "{setup}");
}

#[test]
fn block_scalars_and_valid_yaml_are_left_alone() {
    // Valid YAML never goes through the repair; a block's own lines are never quoted.
    let setup = setup("---\ntitle: |\n  @not quoted\nfooter: \"@ok\"\n---\n\nBody\n");
    assert!(setup.contains("@not quoted"), "{setup}");
    assert!(setup.contains("@ok"), "{setup}");
}

#[test]
fn a_lead_in_stays_with_the_display_equation_it_introduces() {
    let document = build("Divide and conquer gives\n\n$$T(n) = 2T(n/2) + n$$\n\nafter\n");
    assert!(
        body(&document).contains("#block(sticky: true, width: 100%)[#\"Divide and conquer gives\"")
    );
    // An ordinary paragraph before ordinary text is left alone.
    let plain = build("one\n\ntwo\n");
    assert!(!body(&plain).contains("sticky"));
}
