// ============================================================================
//  velin theme: everything about how the PDF LOOKS is in this file.
//  After editing, reinstall:  cargo install --path .
// ============================================================================

// ---- 1. Palette: charcoal and one accent -----------------------------------
// Charcoal does the work; the accent is the second, quieter voice, used only for
// thin rules, markers, links and small marks. The page itself stays white.
// The charcoal and the neutrals below never change. The accent family comes from
// `palette` (assets/theme/palettes.yaml), chosen with `velin --palette`: four hues
// of identical lightness and saturation, so every one of them reads alike.
#let ink       = rgb("#252529") // body text
#let primary   = rgb("#17171a") // charcoal: title, headings, table rules
#let accent    = palette.accent // rules, markers, links, code words
#let muted     = rgb("#6e6c72") // subtitle, date, header, footer, captions
#let hairline  = rgb("#d6d2cd") // the lightest rules and the contents leaders
#let paper-tint = rgb("#f6f4f2") // behind key caps
#let wash      = palette.wash // behind ==highlighted== text: a soft tint of the accent

// ---- 2. Fonts and sizes -----------------------------------------------------
#let serif     = "EB Garamond"
// Garamond's italic delta looks like it wears a hat; that one letter comes from
// New Computer Modern. The last entry supplies the few rare symbols it lacks.
#let mathfont  = (
  (name: "New Computer Modern Math", covers: regex("[δ𝛿𝜹]")),
  "Garamond-Math",
  "New Computer Modern Math",
)
#let mono      = "IBM Plex Mono"
#let body-size = 14pt
// A major-third scale (each step x1.25) from the body, with the title five
// steps up: 11.5 / 14 / 17.5 / 22 / ... / 44.
#let sizes = (
  title: 44pt,
  title-min: 30pt, // a long title shrinks to fit one line, but never below this
  subtitle: 17.5pt,
  h1: body-size * 1.55,
  h2: body-size * 1.26,
  small: body-size * 0.815, // header, footer, captions, footnotes
)

// ---- 3. Page ---------------------------------------------------------------
// Composition rules behind these numbers:
//  * Positive and negative space in golden proportion: the text block fills
//    about 58% of the sheet (close to 1/phi), the margins the rest.
//  * Side margins are 1/7 of the page width; the bottom margin is deeper than
//    the top, so the block sits a little above the optical centre.
//  * 14pt Garamond (the x-height of about 12.5pt Times) over 15 cm gives about
//    80 characters a line, a little over Bringhurst's 45-75; the larger size and
//    the generous leading (0.74 em) keep it comfortable to read.
#let paper   = "a4"
#let margins = (x: 3.0cm, top: 2.6cm, bottom: 3.0cm)

// ---- 4. Callout colours: the same family, rotated around the accent -------
#let callout-colors = {
  let tip = palette.tip
  let success = palette.success
  let warning = palette.warning
  let danger = palette.danger
  (
    note: accent, info: accent, todo: accent,
    abstract: tip, summary: tip, tldr: tip, tip: tip, hint: tip, important: tip,
    success: success, check: success, done: success,
    question: warning, help: warning, faq: warning, warning: warning, caution: warning, attention: warning,
    failure: danger, fail: danger, missing: danger, danger: danger, error: danger, bug: danger,
    example: palette.example,
    quote: muted, cite: muted,
  )
}

// ============================================================================
//  Small building blocks
// ============================================================================

// Letter-spaced small capitals.
#let caps(body, size: 1em, fill: ink, weight: "regular", tracking: 0.07em) = text(
  size: size, fill: fill, weight: weight, tracking: tracking, smallcaps(body),
)

// The short rule under a level-1 heading, and beside the title.
#let short-rule(width: 26pt) = line(length: width, stroke: 0.75pt + accent)

// ============================================================================
//  Elements the converter calls by name
// ============================================================================

#let callout(kind, title, body) = {
  let color = callout-colors.at(kind, default: primary)
  block(
    width: 100%,
    breakable: true,
    stroke: (left: 0.75pt + color),
    inset: (left: 1.15em, y: 0.15em),
    above: 1.5em,
    below: 1.5em,
    {
      block(sticky: true, below: 0.7em, caps(title, size: 1.04em, fill: color, weight: "semibold"))
      body
    },
  )
}

#let thematic-break() = block(width: 100%, above: 2em, below: 2em, align(
  center,
  text(fill: accent, size: 15pt)[❦],
))

#let code-block(lang, code) = raw(block: true, lang: lang, code)

#let md-tag(name) = text(fill: accent, style: "italic", name)

// A wikilink or local-file link: coloured, but there is nowhere to jump to.
#let wikilink(body) = text(fill: accent, body)

#let kbd(body) = box(
  stroke: 0.5pt + hairline,
  fill: paper-tint,
  radius: 2pt,
  inset: (x: 0.35em),
  outset: (y: 0.2em),
  text(font: mono, size: 0.74em, body),
)

#let checkbox(done) = box(
  width: 0.62em,
  height: 0.62em,
  radius: 1pt,
  stroke: 0.6pt + if done { accent } else { muted },
  if done {
    place(dx: 0.1em, dy: 0.09em, curve(
      stroke: 0.9pt + accent,
      curve.move((0em, 0.2em)),
      curve.line((0.14em, 0.37em)),
      curve.line((0.42em, 0.02em)),
    ))
  },
)

// items: ((state, body), ...) where state is true, false, or none (a bullet).
#let task-list(tight: true, items) = block(
  inset: (left: 0.5em),
  grid(
    columns: (auto, 1fr),
    column-gutter: 0.7em,
    row-gutter: if tight { 0.62em } else { 1em },
    ..items
      .map(((state, body)) => (
        if state == none { text(fill: accent, [•]) } else { checkbox(state) },
        if state == true { text(fill: muted, body) } else { body },
      ))
      .flatten()
  ),
)

// booktabs style: no vertical lines, thin rules, a fine oxblood line under the
// column headings.
#let md-table(aligns, header, cells) = align(center, block(
  above: 1.6em, below: 1.6em,
  // Only long tables may break across pages.
  breakable: cells.len() > 12 * aligns.len(),
  {
  set par(justify: false, leading: 0.5em)
  set text(size: 0.93em, number-width: "tabular")
  table(
    columns: aligns.len(),
    align: (x, _) => aligns.at(x) + top,
    stroke: none,
    inset: (x: 0.65em, y: 0.46em),
    table.hline(stroke: 0.6pt + primary),
    table.header(
      ..header.map(h => text(fill: primary, weight: "semibold", h)),
      table.hline(stroke: 0.4pt + accent),
    ),
    ..cells,
    table.hline(stroke: 0.6pt + primary),
  )
}))

#let md-image(path, width: auto, caption: none, block-image: true) = {
  if not block-image {
    if width == auto { box(image(path, height: 1.1em), baseline: 0.2em) }
    else { box(image(path, width: width)) }
  } else {
    let picture = layout(size => {
      let natural = measure(image(path))
      let w = calc.min(if width == auto { natural.width } else { width }, size.width)
      let h = w * (natural.height / natural.width)
      let tallest = 14cm
      if h > tallest { w = w * (tallest / h) }
      align(center, image(path, width: w))
    })
    block(width: 100%, above: 1.8em, below: 1.8em, breakable: false, {
      picture
      if caption != none {
        align(center, text(size: sizes.small, fill: muted, style: "italic", caption))
      }
    })
  }
}

#let missing-image(name) = text(fill: muted, style: "italic", [\[missing image: #name\]])

// Math that velin could not convert is shown as its source, in red.
#let math-error(display, source) = {
  let shown = text(font: mono, size: 0.8em, fill: rgb("#a2342c"), source)
  if display { align(center, shown) } else { shown }
}

// ============================================================================
//  The cover
// ============================================================================

// Text that is as large as the line allows: `size`, or smaller (down to `min`)
// when it would not fit on one line. Longer text then wraps at `min`.
#let fit(body, size: 1em, min: 1em, ..style) = layout(area => {
  let at(pt) = text(size: pt, hyphenate: false, ..style, body)
  let natural = measure(at(size)).width
  let pt = if natural <= area.width { size } else { calc.max(size * (area.width / natural), min) }
  at(pt)
})

// Flush right, from top to bottom:
//   a hairline · the title · the subtitle (italic) · a short oxblood rule ·
//   the author (small capitals) · the date (italic).
// Space is held in the same proportions as the type: the gap above the title
// is the gap below the date, so the block sits evenly in its frame.
#let title-block(title, subtitle, authors, date) = {
  set par(justify: false, leading: 0.36em)
  block(width: 100%, above: 0.5cm, below: 3.2em, {
    set align(right)
    line(length: 100%, stroke: 0.5pt + primary)
    v(1.3cm)
    fit(title, size: sizes.title, min: sizes.title-min, fill: primary, tracking: -0.004em)
    if subtitle != none {
      v(0.5em)
      text(size: sizes.subtitle, style: "italic", fill: muted, subtitle)
    }
    if authors.len() > 0 or date != none {
      v(1.5em)
      short-rule(width: 3cm)
      v(1em)
    }
    if authors.len() > 0 {
      caps(authors.join(", "), size: 14.5pt, fill: primary, tracking: 0.14em)
    }
    if date != none {
      v(0.45em)
      text(size: 13pt, style: "italic", fill: muted, date)
    }
    v(1.3cm)
    line(length: 100%, stroke: 0.5pt + hairline)
  })
}

// ============================================================================
//  Contents
// ============================================================================

#let contents() = {
  show outline.entry: it => {
    let top = it.level == 1
    block(
      above: if top { 0.95em } else { 0.58em },
      link(it.element.location(), it.indented(
        it.prefix(),
        {
          text(fill: if top { ink } else { muted }, it.body())
          h(0.5em)
          box(width: 1fr, repeat(text(fill: hairline)[.], gap: 0.35em))
          h(0.5em)
          text(fill: if top { ink } else { muted }, it.page())
        },
      )),
    )
  }
  set par(justify: false)
  show heading: it => block(width: 100%, below: 16pt, caps(it.body, size: 13pt, fill: primary, tracking: 0.16em))
  block(below: 3.2em, outline(
    title: [Contents],
    depth: 3,
    indent: 1.4em,
  ))
}

// ============================================================================
//  The document
// ============================================================================

#let book(
  title: none,
  subtitle: none,
  authors: (),
  date: none,
  header-text: none,
  footer-text: none,
  page-numbers: true,
  toc: false,
  document-title: "",
  body,
) = {
  set document(title: document-title, author: authors)

  set page(
    paper: paper,
    margin: margins,
    header-ascent: 38%,
    footer-descent: 40%,
    header: context {
      // The title page needs no running header.
      let first = counter(page).get().first() == 1
      if header-text != none and not (first and title != none) {
        align(center, stack(
          dir: ttb,
          spacing: 0.7em,
          caps(header-text, size: sizes.small, fill: muted),
          line(length: 100%, stroke: 0.4pt + hairline),
        ))
      }
    },
    footer: context {
      set text(size: sizes.small, fill: muted)
      let number = if page-numbers { counter(page).display() }
      if footer-text == none {
        align(right, number)
      } else {
        grid(
          columns: (1fr, auto),
          column-gutter: 1em,
          text(style: "italic", footer-text), number,
        )
      }
    },
  )

  // ---- text ----
  set text(spacing: 108%)
  set text(font: serif, size: body-size, fill: ink, lang: "en", number-type: "lining")
  set par(
    justify: true,
    leading: 0.74em,
    spacing: 1.1em,
    // Tiny letter-spacing adjustments even out the word gaps (like microtype).
    justification-limits: (tracking: (min: -0.008em, max: 0.012em)),
  )
  set strong(delta: 200)
  show math.equation: set text(font: mathfont, number-type: "lining")
  show math.equation.where(block: true): set block(above: 1.35em, below: 1.35em, breakable: true)

  // ---- headings: upright throughout, hierarchy by size, weight and case ----
  set heading(numbering: none)
  show heading: set text(hyphenate: false)
  show heading: set par(justify: false, leading: 0.45em)
  show heading.where(level: 1): it => block(width: 100%, above: 38pt, below: 18pt, sticky: true, {
    block(below: 9pt, text(size: sizes.h1, weight: "regular", fill: primary, it.body))
    block(above: 0pt, below: 0pt, short-rule())
  })
  show heading.where(level: 2): it => block(
    above: 1.9em, below: 0.9em, sticky: true,
    text(size: sizes.h2, weight: "semibold", fill: primary, it.body),
  )
  show heading.where(level: 3): it => block(
    above: 1.7em, below: 0.8em, sticky: true,
    caps(it.body, size: body-size * 1.04, weight: "semibold", fill: accent, tracking: 0.1em),
  )
  show heading.where(level: 4): it => block(
    above: 1.4em, below: 0.75em, sticky: true,
    text(weight: "semibold", fill: primary, it.body),
  )
  show selector.or(heading.where(level: 5), heading.where(level: 6)): it => block(
    above: 1.3em, below: 0.7em, sticky: true,
    text(weight: "regular", fill: muted, it.body),
  )

  // ---- lists ----
  set list(
    marker: (text(fill: accent)[•], text(fill: accent)[–], text(fill: accent)[·]),
    indent: 0.5em, body-indent: 0.7em,
  )
  set enum(
    full: false, indent: 0.4em, body-indent: 0.6em,
    numbering: n => text(fill: accent, numbering("1.", n)),
  )

  // ---- links, highlight, quotes, footnotes ----
  show link: set text(fill: accent)
  set highlight(fill: wash, extent: 1.2pt, radius: 1.5pt)
  show quote.where(block: true): it => block(
    width: 100%,
    inset: (x: 1.9em),
    above: 1.5em, below: 1.5em,
    text(style: "italic", fill: ink.lighten(14%), it.body),
  )
  set footnote.entry(
    separator: line(length: 4em, stroke: 0.5pt + accent),
    gap: 0.6em,
  )
  show footnote.entry: set text(size: sizes.small)

  // ---- code: between two thin rules ----
  set raw(theme: "/code.tmTheme", tab-size: 4)
  show raw: set text(font: mono, ligatures: false)
  show raw.where(block: false): set text(size: 1.02em, fill: accent)
  show raw.where(block: true): it => {
    let tag = if it.lang != none {
      place(top + right, text(font: serif, style: "italic", size: sizes.small * 0.92, fill: muted, it.lang))
    }
    // Short listings stay whole; long ones may flow onto the next page.
    let whole = it.text.split("\n").len() > 18
    block(
      width: 100%, breakable: whole, above: 1.4em, below: 1.4em,
      stroke: (top: 0.5pt + accent, bottom: 0.5pt + accent),
      inset: (x: 2pt, y: 0.85em),
      {
        set par(justify: false, leading: 0.68em)
        tag
        set text(size: 0.93em) // about 72 characters per line
        it
      },
    )
  }

  // ---- front of the document ----
  if title != none {
    title-block(title, subtitle, authors, date)
  }
  if toc {
    contents()
  }

  body
}
