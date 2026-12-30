# velin

Turn a Markdown file into a quiet, elegant, LaTeX-style PDF handout. One small
binary for Linux and macOS: no LaTeX, no Typst, no system fonts.

```
velin book.md              # writes book.pdf next to it
velin book.md -o out.pdf   # choose the output
velin book.md -p blue      # choose the colours: red (default), blue, green, violet
```

## Install

**Prebuilt binary** (no Rust needed): download the archive for your system from
the [Releases page](https://github.com/rbwkai/velin/releases) (Linux x86-64,
macOS Apple Silicon or Intel), unpack it and put the `velin` file somewhere on
your `PATH`, for example `~/.local/bin`.

**With Cargo** (Rust 1.92 or newer, and a C linker such as `build-essential`):

```
cargo install --git https://github.com/rbwkai/velin
```

**From a clone:**

```
git clone https://github.com/rbwkai/velin
cd velin
cargo install --path .
```

The first build downloads the dependencies and takes several minutes. If `velin`
is not found afterwards, add `~/.cargo/bin` to your `PATH`.

## Document properties

Optional, written as Obsidian properties at the top of the file:

```yaml
---
title: Notes on Computation
subtitle: A small handout
author: Your Name            # or a list: [A, B]
date: December 2026
header: Running header text  # default: the title; false = none
footer: @yourhandle          # default: none; a leading @ is fine
page-numbers: true           # default: true
toc: true                    # default: false
strict-line-breaks: false    # true = join single newlines
---
```

Without a `title`, no title block is printed.

As in Obsidian, a single newline is a line break. If your files are
hard-wrapped at a fixed width, set `strict-line-breaks: true`.

## What is supported

- Headings, bold, italic, strikethrough, `==highlight==`, inline code, quotes,
  horizontal rules, footnotes, links and bare URLs
- Bulleted, numbered, nested and task lists
- Tables with column alignment, fenced code with syntax colouring
- Math: `$inline$` and `$$block$$`, aligned/cases/matrix/array environments,
  `\tag`, `\newcommand`, `\def`, `\DeclareMathOperator`
- Obsidian: callouts, `[[wikilinks]]`, `![[image.png|300]]`, `#tags`,
  `%%comments%%`
- HTML: `<br> <u> <sub> <sup> <mark> <kbd>` and
  `<div style="page-break-after: always;"></div>` for a new page

## Limits

- Math is converted from LaTeX to Typst, not run through TeX. Common MathJax
  commands work; chemistry (`\ce`), TikZ and other packages do not. An
  unsupported command is shown in red in the PDF and reported with its line
  number, and the rest of the document still builds.
- Web images are not downloaded; use local files.
- `![[another note]]` is not embedded, and links to other notes are coloured
  but not clickable. Callout folding is ignored. Mermaid shows as code.
- The built-in fonts have no emoji, Bengali or CJK. velin warns you about
  characters it cannot draw (see below to add a font).

## Where to change things

| I want to change...                      | Edit                              |
| ---------------------------------------- | --------------------------------- |
| The accent colours (the palettes)        | `assets/theme/palettes.yaml`      |
| Charcoal, fonts, sizes, margins, paper   | `assets/theme/theme.typ` (top)    |
| Headings, title block, header, footer    | `assets/theme/theme.typ`          |
| Callout colours, table and code styling  | `assets/theme/theme.typ`          |
| Syntax highlighting (a template)         | `assets/theme/code.tmTheme`       |
| Add a font                               | `assets/fonts/` + `src/engine/fonts.rs` |
| Add a math symbol                        | `src/math/symbols.rs`             |
| Add a math command                       | `src/math/parser.rs`              |
| Matrices, cases, aligned equations       | `src/math/environments.rs`        |
| `\newcommand` handling                   | `src/math/macros.rs`              |
| Document properties                      | `src/metadata.rs`                 |
| Paragraphs, lists, tables, code blocks   | `src/markdown/blocks.rs`          |
| Text styles, footnotes, images in text   | `src/markdown/inlines.rs`         |
| Callouts / links / HTML                  | `src/markdown/{callouts,links,html}.rs` |
| Math delimiters, comments, embeds        | `src/preprocess/mod.rs`           |
| Command-line options                     | `src/main.rs`                     |
| How a palette reaches the theme          | `src/palette.rs`                  |

The theme and fonts are compiled into the binary, so after any change run
`cargo install --path .` again.

**Adding a font** (for example Bengali): copy the `.ttf` into `assets/fonts/`
and add an `include_bytes!` line to `EXTRA_FONTS` in `src/engine/fonts.rs`.
It is then used automatically for characters the main font lacks.

## How it works

```
book.md -> preprocess -> metadata + markdown (+ math) -> Typst source -> PDF
```

`velin book.md --typst` writes the intermediate Typst source, which helps when
debugging the layout.

## Tests

```
cargo test --release
```

## The look

EB Garamond for text, Garamond Math for equations, IBM Plex Mono for code. The
page is white and carries no boxes or panels: it is text, thin rules, and two
colours. **Charcoal** does the work (title, headings, table rules); an **accent**
is the second, quieter voice (short rules, list markers, links, code keywords).
The proportions follow a few old, well-tested laws of page composition:

- **Positive and negative space in golden proportion.** The text block fills
  about 58% of an A4 sheet, close to 1/φ (0.618), and the margins the rest.
- **Margins in proportion to the sheet.** Sides are 1/7 of the page width
  (3 cm). The bottom margin (3 cm) is deeper than the top (2.6 cm), so the block
  sits slightly above the optical centre (after Van de Graaf and Tschichold).
- **A measure kept readable.** 14 pt Garamond has the x-height of about 12.5 pt
  Times. A 15 cm line holds about 80 characters (Bringhurst: 45 to 75 is ideal),
  so the leading is generous: 0.74 em.
- **One modular scale.** Sizes step by a major third (×1.25) from the body:
  11.5 / 14 / 17.5 / 22 / 44 pt. Headings are upright and differ by size,
  weight and case, never by decoration or italics.
- **Thin rules only.** Nothing is heavier than 0.75 pt.
- **The cover is flush right.** A hairline, the title as large as one line
  allows (a long title shrinks, down to 30 pt, then wraps), the subtitle in
  italics, a short oxblood rule, the author in small capitals, the date in
  italics.

All of it is in the first sections of `assets/theme/theme.typ`.

## Palettes

Choose the colours with `-p` / `--palette` (`--theme` and `-t` also work):

```
velin notes.md -p green
```

| `--palette` | Character | Accent | Wash (`==highlight==`) |
| --- | --- | --- | --- |
| `red` (default) | oxblood | `#742a36` | `#f5e1e2` |
| `blue` | midnight blue | `#11487d` | `#dce8f5` |
| `green` | deep spruce | `#135341` | `#d9ebe4` |
| `violet` | aubergine | `#543573` | `#e9e3f2` |

Only the accent changes. The charcoal, the neutrals, the type and every position
on the page are identical in all four (the tests check this word for word), and
the four are one family: the accents share a lightness (OKLCH L = 0.396), the
callout and code colours share another (L = 0.47), and each hue is shown at the
same share of the saturation it can reach. The callout and code colours rotate
around the accent so that none of them is ever mistaken for it; in `violet`, for
example, the "example" callout turns blue. Sample documents: `demo/demo.pdf`
(red) and `demo/demo-blue.pdf`, `demo/demo-green.pdf`, `demo/demo-violet.pdf`.

To add a palette, copy a block in `assets/theme/palettes.yaml`, rename it and
change the hexes; it is picked up by name. A test keeps every palette complete
and at the same lightness.

## Fonts and licences

EB Garamond, Garamond Math and IBM Plex Mono are in `assets/fonts/`, each under
the SIL Open Font License. New Computer Modern (GUST Font Licence), from the
`typst-assets` crate, supplies δ and a few rare symbols Garamond lacks.

## Licence

MIT, see `LICENSE`. The bundled fonts keep their own licences (above).
