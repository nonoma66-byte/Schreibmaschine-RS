// =============================================================================
// Schreibmaschine RS — Universelle Typst-Master-Vorlage (MVP)
// Ablage: assets/templates/universal.typ
//
// Alle Layout- und Typografie-Entscheidungen liegen zentral hier.
// Manuskripte (.typ) enthalten ausschließlich reines Prosa-Typst.
//
// Eingaben über sys.inputs:
//   - config     : JSON-Objekt (EffectiveExportConfig aus sm-core)
//   - chapters   : JSON-Array mit root-relativen Kapitelpfaden (z. B. ["/kapitel_01.typ"])
//   - manuscript : Einzelner root-relativer Manuskriptpfad (Fallback)
// =============================================================================

#let _cfg = json(bytes(sys.inputs.at("config", default: "{}")))
#let _page = _cfg.at("page", default: (:))
#let _typo = _cfg.at("typography", default: (:))
#let _struct = _cfg.at("structure", default: (:))
#let _head = _cfg.at("headers", default: (:))
#let _meta = _cfg.at("meta", default: (:))

// --- 1. Seite & Bindung ---
#let paper_key = _page.at("paper", default: "a4")
#let width_mm = _page.at("width_mm", default: none)
#let height_mm = _page.at("height_mm", default: none)
#let two_sided = _page.at("two_sided", default: false)
#let margin_inside = _page.at("margin_inside_mm", default: 25.0) * 1mm
#let margin_outside = _page.at("margin_outside_mm", default: 25.0) * 1mm
#let margin_top = _page.at("margin_top_mm", default: 25.0) * 1mm
#let margin_bottom = _page.at("margin_bottom_mm", default: 25.0) * 1mm

// --- 2. Typografie & Absatzstil ---
#let font_family = _typo.at("font_family", default: "serif")
#let font_size = _typo.at("font_size_pt", default: 11.0) * 1pt
#let line_leading = _typo.at("line_leading_em", default: 0.65) * 1em
#let use_justify = _typo.at("justify", default: true)
#let par_style = _typo.at("par_style", default: "halfskip")
#let doc_lang = _typo.at("lang", default: "de")

// --- 3. Struktur & Metadaten ---
#let chapter_start = _struct.at("chapter_start", default: "flow")
#let heading_numbering = _struct.at("heading_numbering", default: "none")
#let show_frontmatter = _struct.at("show_frontmatter", default: false)

#let doc_title = _meta.at("title", default: "")
#let doc_subtitle = _meta.at("subtitle", default: "")
#let doc_author = _meta.at("author", default: "")

// --- 4. Kopf- & Fußzeilen ---
#let header_mode = _head.at("header_mode", default: "none")
#let header_rule = _head.at("header_rule", default: true)
#let page_num_pos = _head.at("page_num_pos", default: "bottom-center")
#let page_num_first = _head.at("page_num_first", default: true)

#let body_fonts = if font_family == "sans" {
  ("Libertinus Sans", "Calibri", "Arial", "Segoe UI Symbol")
} else if font_family == "cmr" {
  ("New Computer Modern", "Libertinus Serif", "Georgia", "Segoe UI Symbol")
} else {
  ("Libertinus Serif", "Georgia", "Times New Roman", "Segoe UI Symbol")
}

#let page_setup = if paper_key == "custom" and width_mm != none and height_mm != none {
  (width: width_mm * 1mm, height: height_mm * 1mm)
} else if paper_key == "a5" {
  (paper: "a5")
} else {
  (paper: "a4")
}

#let page_margin = if two_sided {
  (
    inside: margin_inside,
    outside: margin_outside,
    top: margin_top,
    bottom: margin_bottom,
  )
} else {
  (
    left: margin_inside,
    right: margin_outside,
    top: margin_top,
    bottom: margin_bottom,
  )
}

#set page(
  ..page_setup,
  margin: page_margin,
  header-ascent: 35%,
  footer-descent: 35%,
  header: context {
    let p = here().page()
    if p == 1 or header_mode == "none" {
      none
    } else {
      let label_txt = if header_mode == "title" {
        doc_title
      } else if header_mode == "section" {
        let prev = query(selector(heading.where(level: 1)).before(here()))
        if prev.len() > 0 { prev.last().body } else { doc_title }
      } else {
        ""
      }
      if label_txt != "" {
        set text(size: 8.5pt, fill: luma(90))
        let h_align = if two_sided and calc.even(p) { left } else if two_sided { right } else { left }
        align(h_align, label_txt)
        if header_rule {
          v(-0.65em)
          line(length: 100%, stroke: 0.4pt + luma(185))
        }
      }
    }
  },
  footer: context {
    let p = here().page()
    let disp = counter(page).get().first()
    if p == 1 and not page_num_first {
      none
    } else if page_num_pos == "bottom-center" {
      align(center, text(size: 9pt, fill: luma(75), [#disp]))
    } else if page_num_pos == "bottom-right" {
      align(right, text(size: 9pt, fill: luma(75), [#disp]))
    } else if page_num_pos == "bottom-outer" {
      let f_align = if two_sided and calc.even(p) { left } else { right }
      align(f_align, text(size: 9pt, fill: luma(75), [#disp]))
    } else {
      none
    }
  },
)

// --- 5. Grundtypografie & Mikrotypografie ---
#set text(
  font: body_fonts,
  size: font_size,
  fill: luma(20),
  lang: doc_lang,
  region: if doc_lang == "de" { "DE" } else { auto },
  hyphenate: true,
  costs: (
    widow: 100%,
    orphan: 100%,
  ),
)

// Verhindert TeX-Ligaturen (!` -> ¡ und ?` -> ¿)
#show "!": it => it + sym.wj
#show "?": it => it + sym.wj

// Kursiv-Ausgleich nach schließenden Anführungszeichen
#show emph: it => {
  show regex("[“”‘’»«]"): q => q + sym.wj + box(width: 0.13em)
  it
}

#set par(
  justify: use_justify,
  leading: line_leading,
  spacing: if par_style == "indent" { 0.65em } else { 1.05em },
  first-line-indent: if par_style == "indent" { 1.2em } else { 0pt },
)

// --- 6. Überschriften ---
#set heading(numbering: if heading_numbering == "none" { none } else { heading_numbering })

#show heading: set align(left)
#show heading: set text(weight: "bold")
#show heading: set par(first-line-indent: 0pt, justify: false)
#show heading: set block(sticky: true)

#show heading.where(level: 1): set text(size: 1.45em)
#show heading.where(level: 1): set block(above: 1.6em, below: 0.8em)
#show heading.where(level: 1): it => {
  if chapter_start == "right" {
    pagebreak(weak: true, to: "odd")
  } else if chapter_start == "any" {
    pagebreak(weak: true)
  }
  it
}

#show heading.where(level: 2): set text(size: 1.2em)
#show heading.where(level: 2): set block(above: 1.2em, below: 0.65em)

#show heading.where(level: 3): set text(size: 1.05em)
#show heading.where(level: 3): set block(above: 0.9em, below: 0.45em)

// --- 7. Fußnoten, Tabellen, Zitate, Code ---
#set footnote.entry(
  indent: 0pt,
  gap: 0.5em,
  clearance: 1em,
  separator: line(length: 30%, stroke: 0.45pt + luma(120)),
)

#show footnote.entry: it => {
  context {
    let loc = it.note.location()
    let num = numbering(it.note.numbering, ..counter(footnote).at(loc))
    set text(size: 0.85em)
    set par(justify: true, leading: 0.55em, first-line-indent: 0pt)
    grid(
      columns: (1.8em, 1fr),
      column-gutter: 0pt,
      align: (left + top, left + top),
      [#num],
      it.note.body,
    )
  }
}

#show table: set text(size: 0.92em)
#show table: set par(first-line-indent: 0pt, justify: false)
#set table(
  stroke: (x: none, y: 0.4pt + luma(180)),
  inset: (x: 0.55em, y: 0.4em),
)

#show quote.where(block: true): it => {
  pad(left: 1.2em, right: 0.8em, top: 0.4em, bottom: 0.4em, text(style: "italic", it))
}

#show raw.where(block: true): it => {
  block(
    width: 100%,
    fill: luma(246),
    inset: 8pt,
    radius: 3pt,
    text(size: 0.88em, it),
  )
}

// --- 8. Optionale Titelei ---
#if show_frontmatter and doc_title != "" {
  if two_sided {
    align(center + horizon)[
      #if doc_author != "" [
        #text(size: 1.05em, tracking: 0.08em, fill: luma(70), upper(doc_author))
        #v(1.2em)
      ]
      #text(size: 2.0em, weight: "bold", doc_title)
      #if doc_subtitle != "" [
        #v(0.7em)
        #text(size: 1.15em, style: "italic", fill: luma(60), doc_subtitle)
      ]
    ]
    pagebreak(to: "odd")
  } else {
    block(below: 1.8em)[
      #set par(first-line-indent: 0pt, justify: false)
      #text(size: 1.8em, weight: "bold", doc_title)
      #if doc_subtitle != "" [
        #linebreak()
        #v(0.25em)
        #text(size: 1.08em, fill: luma(70), doc_subtitle)
      ]
      #if doc_author != "" [
        #linebreak()
        #v(0.35em)
        #text(size: 0.95em, fill: luma(90), doc_author)
      ]
      #v(0.6em)
      #line(length: 100%, stroke: 0.5pt + luma(180))
    ]
  }
}

// --- 9. Manuskript einbinden ---
#let _chapters_raw = sys.inputs.at("chapters", default: "")
#let _manuscript_raw = sys.inputs.at("manuscript", default: "")

#if _chapters_raw != "" {
  let _chapters = json(bytes(_chapters_raw))
  for _path in _chapters {
    include _path
  }
} else if _manuscript_raw != "" {
  include _manuscript_raw
}
