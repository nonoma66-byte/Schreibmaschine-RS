// =============================================================================
// Schreibmaschine RS — Universelle Typst-Master-Vorlage (MVP)
// Ablage: assets/templates/universal.typ
//
// Alle Layout- und Typografie-Entscheidungen liegen zentral hier.
// Manuskripte (.typ) enthalten ausschließlich reines Prosa-Typst.
//
// Eingaben über sys.inputs:
//   - config     : JSON-Objekt (EffectiveExportConfig aus sm-core)
//   - book_plan  : Optionaler JSON-Bauplan für [[book]] (Spec 013)
//   - chapters   : JSON-Array mit root-relativen Kapitelpfaden (z. B. ["/kapitel_01.typ"])
//   - manuscript : Einzelner root-relativer Manuskriptpfad (Fallback)
// =============================================================================

#let _cfg = json(bytes(sys.inputs.at("config", default: "{}")))
#let _page = _cfg.at("page", default: (:))
#let _typo = _cfg.at("typography", default: (:))
#let _struct = _cfg.at("structure", default: (:))
#let _head = _cfg.at("headers", default: (:))
#let _fn_cfg = _cfg.at("footnotes", default: (:))
#let _meta = _cfg.at("meta", default: (:))
#let _proof = _cfg.at("proof", default: (:))
#let _letter = _cfg.at("letter", default: none)
#let _tables = _cfg.at("tables", default: (:))
#let _recipes = _cfg.at("recipes", default: (:))
#let _mc = _cfg.at("margin_column", default: (:))
#let _hist = _cfg.at("historical", default: (:))
#let _margin_glossary = _cfg.at("margin_glossary", default: ())
#let _mc_enabled = _mc.at("enabled", default: false)
#let _mc_width_raw = _mc.at("width", default: "48mm")
#let _mc_gutter_raw = _mc.at("gutter", default: "6mm")
#let _mc_footnotes = lower(str(_mc.at("footnotes", default: "bottom")))
#let _mc_timeline_continue = _mc.at("timeline_continue", default: true)
#let _mc_par_nums = _mc.at("paragraph_numbers", default: false)
#let _hist_rubrum_raw = _hist.at("rubrum_color", default: "#9e1b1b")
#let _hist_alinea_blue_raw = _hist.at("alinea_blue", default: "#1d4e89")
#let _hist_alinea_alt = _hist.at("alinea_alternate", default: false)
#let _hist_alinea_svg = _hist.at("alinea_svg", default: none)
#let _hist_keep_zwangslig = _hist.at("keep_zwangsligaturen", default: true)
#let _hist_gesperrt_raw = _hist.at("gesperrt_tracking", default: "0.12em")
#let _hist_antiqua_font = _hist.at("antiqua_font", default: none)
#let _hist_ligatures = _hist.at("historical_ligatures", default: false)
#let _hist_manicula_svg = _hist.at("manicula_svg", default: none)
#let _sk = _cfg.at("setzkasten", default: (:))
#let _sk_res = _sk.at("resolved", default: none)
#let _sk_chapter_head = _sk.at("chapter_head", default: false)
#let _sk_framed_nums = _sk.at("framed_page_numbers", default: false)
#let _sk_mirror_corners = _sk.at("mirror_corners", default: false)
#let _sk_footer_progress = _sk.at("footer_progress", default: false)
#let _sk_auto_dropcap = _sk.at("auto_dropcap", default: false)
#let proof_mode = _proof.at("mode", default: "clean")
#let proof_watermark = _proof.at("watermark", default: false)
#let _has_book_plan = sys.inputs.at("book_plan", default: "") != ""
#let _book_plan = if _has_book_plan { json(bytes(sys.inputs.at("book_plan"))) } else { none }

// --- 1. Seite & Bindung ---
#let paper_key = _page.at("paper", default: "a4")
#let width_mm = _page.at("width_mm", default: none)
#let height_mm = _page.at("height_mm", default: none)
#let two_sided = _page.at("two_sided", default: false)
#let margin_mode = _page.at("margin_mode", default: "free")
#let page_orientation = _page.at("orientation", default: "portrait")
#let binding_correction = _page.at("binding_correction_mm", default: 0.0) * 1mm
#let din5008_form = _page.at("din5008_form", default: "B")
#let din5008_fold_marks = _page.at("din5008_fold_marks", default: true)
#let _has_letter = margin_mode == "din5008" and _letter != none
#let _letter_show_guide = if _has_letter { _letter.at("show_window_guide", default: false) } else { false }
#let _letter_footer_cols = if _has_letter {
  _letter.at("footer_columns", default: ()).filter(s => type(s) == str and s.trim() != "")
} else {
  ()
}
#let margin_inside = _page.at("margin_inside_mm", default: 25.0) * 1mm
#let margin_outside = _page.at("margin_outside_mm", default: 25.0) * 1mm
#let margin_top = _page.at("margin_top_mm", default: 25.0) * 1mm
#let margin_bottom = _page.at("margin_bottom_mm", default: 25.0) * 1mm
#let page_columns = calc.max(1, calc.min(2, int(_page.at("columns", default: 1))))
#let page_column_gutter_raw = _page.at("column_gutter", default: "5mm")
#let page_bleed = _page.at("bleed_mm", default: 0.0) * 1mm
#let crop_marks = _page.at("crop_marks", default: false)

// --- 2. Typografie & Absatzstil ---
#let font_family = _typo.at("font_family", default: "serif")
#let font_size = _typo.at("font_size_pt", default: 11.0) * 1pt
#let line_leading = _typo.at("line_leading_em", default: 0.65) * 1em
#let use_justify = _typo.at("justify", default: true)
#let par_style = _typo.at("par_style", default: "halfskip")
#let doc_lang = _typo.at("lang", default: "de")
#let caption_size_key = _typo.at("caption_size", default: "small")
#let caption_italic = _typo.at("caption_italic", default: true)
#let use_oldstyle_figures = _typo.at("oldstyle_figures", default: false)
#let use_pure_black = _typo.at("pure_black_text", default: false)
#let quotes_key = _typo.at("quotes", default: none)

// Typografische Anführungszeichen (Spec 012: 3-Stufen-Kaskade)
#let _smartquote_for(key, fallback_lang) = {
  let k = if key != none and key != "" {
    lower(key)
  } else {
    let fl = lower(fallback_lang)
    if fl.starts-with("de-ch") or fl.starts-with("de_ch") {
      "ch-guillemets"
    } else if fl.starts-with("en") {
      "en"
    } else if fl.starts-with("fr") {
      "fr"
    } else {
      "de-standard"
    }
  }
  if k == "de-guillemets" {
    (double: ("»", "«"), single: ("›", "‹"))
  } else if k == "ch-guillemets" {
    (double: ("«", "»"), single: ("‹", "›"))
  } else if k == "en" {
    (double: ("“", "”"), single: ("‘", "’"))
  } else if k == "fr" {
    (double: ("«\u{202f}", "\u{202f}»"), single: ("‹\u{202f}", "\u{202f}›"))
  } else {
    (double: ("„", "“"), single: ("‚", "‘"))
  }
}

// --- 3. Struktur & Metadaten ---
#let chapter_start = _struct.at("chapter_start", default: "flow")
#let heading_numbering = _struct.at("heading_numbering", default: "none")
#let show_frontmatter = _struct.at("show_frontmatter", default: false)

#let doc_title = _meta.at("title", default: "")
#let doc_subtitle = _meta.at("subtitle", default: "")
#let doc_author = _meta.at("author", default: "")
#let doc_editor = _meta.at("editor", default: "")
#let doc_volume = _meta.at("volume", default: "")
#let doc_isbn = _meta.at("isbn", default: "")

// --- 3b. Fußnoten-Einstellungen (Spec 013) ---
#let fn_numbering = _fn_cfg.at("numbering", default: "project")
#let fn_style = _fn_cfg.at("style", default: "hanging")
#let fn_hanging_raw = _fn_cfg.at("hanging_indent", default: "1.5em")

#let _parse_len(raw, fallback) = {
  if type(raw) == length {
    raw
  } else if type(raw) == str {
    let s = raw.trim()
    let num_re = regex("^[0-9]+(\\.[0-9]+)?$")
    if s.ends-with("em") {
      let n = s.slice(0, s.len() - 2).trim()
      if n.find(num_re) != none { float(n) * 1em } else { fallback }
    } else if s.ends-with("pt") {
      let n = s.slice(0, s.len() - 2).trim()
      if n.find(num_re) != none { float(n) * 1pt } else { fallback }
    } else if s.ends-with("mm") {
      let n = s.slice(0, s.len() - 2).trim()
      if n.find(num_re) != none { float(n) * 1mm } else { fallback }
    } else if s.ends-with("cm") {
      let n = s.slice(0, s.len() - 2).trim()
      if n.find(num_re) != none { float(n) * 1cm } else { fallback }
    } else {
      fallback
    }
  } else {
    fallback
  }
}

#let _parse_ratio_or_len(raw, fallback) = {
  if type(raw) == length or type(raw) == ratio or type(raw) == relative or type(raw) == fraction {
    raw
  } else if type(raw) == str {
    let s = raw.trim()
    let num_re = regex("^[0-9]+(\\.[0-9]+)?$")
    if s.ends-with("%") {
      let n = s.slice(0, s.len() - 1).trim()
      if n.find(num_re) != none { float(n) * 1% } else { fallback }
    } else if s.ends-with("fr") {
      let n = s.slice(0, s.len() - 2).trim()
      if n.find(num_re) != none { float(n) * 1fr } else { fallback }
    } else {
      _parse_len(s, fallback)
    }
  } else {
    fallback
  }
}

#let _sm_parse_hex_color(raw, fallback) = {
  if type(raw) == color {
    raw
  } else if type(raw) == str {
    let s = raw.trim()
    if s == "" or lower(s) == "none" {
      fallback
    } else if s.find(regex("^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$")) != none {
      rgb(s)
    } else {
      fallback
    }
  } else {
    fallback
  }
}

#let _sm_parse_opt_color(raw) = {
  if raw == none {
    none
  } else if type(raw) == color {
    raw
  } else if type(raw) == str {
    let s = raw.trim()
    if s == "" or lower(s) == "none" {
      none
    } else {
      _sm_parse_hex_color(s, none)
    }
  } else {
    none
  }
}

#let _sm_as_bool(raw, fallback) = {
  if raw == auto or raw == none {
    fallback
  } else if type(raw) == bool {
    raw
  } else if type(raw) == str {
    let s = lower(raw.trim())
    if s == "true" or s == "1" or s == "ja" {
      true
    } else if s == "false" or s == "0" or s == "nein" {
      false
    } else {
      fallback
    }
  } else {
    fallback
  }
}

// --- 3c. Projekt-Standards für Tabellen & Rezepte (Spec 027) ---
#let _tbl_border = _tables.at("border", default: "booktabs")
#let _tbl_zebra = _tables.at("zebra", default: "none")
#let _tbl_header_bg = _tables.at("header_bg", default: "#EAE6DC")
#let _tbl_zebra_bg = _tables.at("zebra_bg", default: "#F5F3EE")
#let _tbl_density = _tables.at("density", default: "normal")
#let _tbl_stroke_width = _tables.at("stroke_width", default: "")
#let _tbl_caption_pos = _tables.at("caption_pos", default: "top")
#let _tbl_full_width = _tables.at("full_width", default: true)
#let _tbl_footer_hl = _tables.at("footer_hl", default: false)

#let _recipe_layout = _recipes.at("layout", default: "randspalte-links")
#let _recipe_spalte = _recipes.at("spalte", default: "34%")
#let _recipe_akzent = _recipes.at("akzent", default: "")
#let _recipe_sw = _recipes.at("sw", default: false)
#let _recipe_bild_pos = _recipes.at("bild_pos", default: "oben")
#let _recipe_zeiten = _recipes.at("zeiten", default: true)
#let _recipe_geschirr = _recipes.at("geschirr", default: true)
#let _recipe_tags = _recipes.at("tags", default: true)
#let _recipe_hervorhebung = _recipes.at("hervorhebung", default: true)

// --- 3d. Setzkasten-Hilfsfunktionen & Farb-Injektion (Spec 023) ---
#let _sk_color_mode = lower(str(_sk.at("color_mode", default: if _sk_res != none { _sk_res.at("color_mode", default: "") } else { "" })))
#let _sk_initial_style = lower(str(_sk.at("initial_style", default: if _sk_res != none { _sk_res.at("initial_style", default: "klassisch") } else { "klassisch" })))
#let _sk_is_bw = _sk_color_mode == "buchdruck-sw" or use_pure_black
#let _sk_primary_hex = if _sk_is_bw or _sk_color_mode == "zweifarb" {
  "#000000"
} else if _sk_res != none and str(_sk_res.at("primary", default: "")).trim() != "" {
  str(_sk_res.at("primary")).trim()
} else {
  "#2b2b2b"
}
#let _sk_accent_hex = if _sk_is_bw {
  "#000000"
} else if _sk_res != none and str(_sk_res.at("accent", default: "")).trim() != "" {
  str(_sk_res.at("accent")).trim()
} else {
  "#8b2626"
}
#let _sk_primary_col = if _sk_is_bw { cmyk(0%, 0%, 0%, 100%) } else { _sm_parse_hex_color(_sk_primary_hex, luma(35)) }
#let _sk_accent_col = if _sk_is_bw { cmyk(0%, 0%, 0%, 100%) } else { _sm_parse_hex_color(_sk_accent_hex, rgb("#8b2626")) }

#let _sm_sk_svg_bytes(raw_svg, is_html, accent_override: none) = {
  let eff_prim = if is_html and _sk_is_bw { "currentColor" } else { _sk_primary_hex }
  let eff_acc = if accent_override != none and not _sk_is_bw {
    str(accent_override)
  } else if is_html and _sk_is_bw {
    "currentColor"
  } else {
    _sk_accent_hex
  }
  let out = str(raw_svg).replace("{{primary}}", eff_prim).replace("{{accent}}", eff_acc)
  if not is_html {
    out = out.replace("currentColor", eff_prim)
  }
  bytes(out)
}

#let _sm_sk_elem(key) = {
  if _sk_res == none { none } else { _sk_res.at(key, default: none) }
}

#let fn_hanging_len = _parse_len(fn_hanging_raw, 1.5em)
#let page_column_gutter = _parse_len(page_column_gutter_raw, 5mm)

// Zustände für Vakatseiten, Kapitelstarts, Spaltenzahl, Seitennummerierung & Kolumnentitel
#let _sm_num_fmt = state("sm-num-fmt", "1")
#let _sm_cur_chapter = state("sm-cur-chapter", (title: "", authors: ""))
#let _sm_active_cols = state("sm-active-cols", page_columns)

#let _sm_page_margins_at(p) = {
  if two_sided {
    if calc.even(p) {
      (left: margin_outside, right: margin_inside + binding_correction)
    } else {
      (left: margin_inside + binding_correction, right: margin_outside)
    }
  } else {
    (left: margin_inside, right: margin_outside)
  }
}

#let _sm_content_to_plain(el) = {
  if type(el) == str {
    el
  } else if type(el) == content {
    if el.has("text") {
      el.text
    } else if el.has("children") {
      el.children.map(ch => _sm_content_to_plain(ch)).join("")
    } else if el.has("body") {
      _sm_content_to_plain(el.body)
    } else {
      ""
    }
  } else {
    str(el)
  }
}

// Seitenumbruch mit nativer Rechts-/Links-Steuerung (konvergenzfrei, Spec 013 / Spec 016)
#let _sm_break(kind) = {
  if kind == "page" or kind == "any" {
    pagebreak(weak: true)
  } else if kind == "right" {
    pagebreak(weak: true, to: "odd")
  } else if kind == "left" {
    pagebreak(weak: true, to: "even")
  }
}

// Eigenständige Vakatseite (ohne Kopf-/Fußzeile)
#let vakat = {
  pagebreak(weak: true)
  [#metadata(true) <sm-vakat-page>]
  pagebreak()
}

#let _sm_is_vakat_page(p) = {
  query(<sm-vakat-page>).any(m => m.location().page() == p)
}

#let _sm_is_no_header_page(p) = {
  query(<sm-no-header-page>).any(m => m.location().page() == p)
}

#let _fn_page_ordinal(loc) = {
  let pg = loc.page()
  query(selector(footnote).before(loc, inclusive: false)).filter(f => f.location().page() == pg).len() + 1
}

#let _sm_num_code(key) = {
  if key == "none" {
    "none"
  } else if key == "roman" {
    "i"
  } else if key == "Roman" {
    "I"
  } else if key == "arabic" {
    "1"
  } else {
    none
  }
}

// --- 4. Kopf- & Fußzeilen ---
#let header_mode = _head.at("header_mode", default: "none")
#let header_rule = _head.at("header_rule", default: true)
#let page_num_pos = _head.at("page_num_pos", default: "bottom-center")
#let page_num_first = _head.at("page_num_first", default: true)

#let body_font_override = _typo.at("body_font", default: none)
#let heading_font_override = _typo.at("heading_font", default: none)

#let body_fonts = if font_family == "sans" {
  ("Libertinus Sans", "Noto Sans", "Libertinus Serif", "Calibri", "Arial", "Segoe UI Symbol")
} else if font_family == "cmr" {
  ("New Computer Modern", "Libertinus Serif", "Noto Serif", "Georgia", "Segoe UI Symbol")
} else if font_family == "mono" {
  ("DejaVu Sans Mono", "Courier Prime", "Courier New", "Libertinus Serif", "Segoe UI Symbol")
} else {
  ("Libertinus Serif", "Noto Serif", "Georgia", "Times New Roman", "Segoe UI Symbol")
}

#let eff_body_fonts = if body_font_override != none and str(body_font_override).trim() != "" {
  (str(body_font_override).trim(), ..body_fonts)
} else {
  body_fonts
}

#let eff_heading_fonts = if heading_font_override != none and str(heading_font_override).trim() != "" {
  (str(heading_font_override).trim(), ..eff_body_fonts)
} else {
  eff_body_fonts
}

#let _base_dims = if paper_key == "custom" and width_mm != none and height_mm != none {
  (width_mm * 1mm, height_mm * 1mm)
} else if paper_key == "a5" {
  (148mm, 210mm)
} else {
  (210mm, 297mm)
}

#let _trim_w = if page_orientation == "landscape" { _base_dims.at(1) } else { _base_dims.at(0) }
#let _trim_h = if page_orientation == "landscape" { _base_dims.at(0) } else { _base_dims.at(1) }

#let page_setup = if page_bleed > 0pt {
  (width: _trim_w + 2 * page_bleed, height: _trim_h + 2 * page_bleed)
} else if paper_key == "custom" and width_mm != none and height_mm != none {
  (width: width_mm * 1mm, height: height_mm * 1mm)
} else if paper_key == "a5" {
  (paper: "a5")
} else {
  (paper: "a4")
}

#let _mc_width = _parse_len(_mc_width_raw, 48mm)
#let _mc_gutter = _parse_len(_mc_gutter_raw, 6mm)
#let _hist_gesperrt_tracking = _parse_len(_hist_gesperrt_raw, 0.12em)
#let _hist_rubrum_col = _sm_parse_hex_color(_hist_rubrum_raw, rgb("#9e1b1b"))
#let _hist_alinea_blue_col = _sm_parse_hex_color(_hist_alinea_blue_raw, rgb("#1d4e89"))
#let _eff_margin_outside = if _mc_enabled {
  calc.max(margin_outside, _mc_width + _mc_gutter + 10mm)
} else {
  margin_outside
}

#let page_margin = if two_sided {
  (
    inside: margin_inside + binding_correction + page_bleed,
    outside: _eff_margin_outside + page_bleed,
    top: margin_top + page_bleed,
    bottom: margin_bottom + page_bleed,
  )
} else {
  (
    left: margin_inside + page_bleed,
    right: _eff_margin_outside + page_bleed,
    top: margin_top + page_bleed,
    bottom: margin_bottom + page_bleed,
  )
}

#let _crop_marks_fg = if crop_marks and page_bleed > 0pt {
  let b = page_bleed
  let ml = calc.min(2.5mm, b)
  let st = 0.25pt + cmyk(0%, 0%, 0%, 100%)
  context {
    // Oben links
    place(top + left, dx: 0pt, dy: b, line(length: ml, stroke: st))
    place(top + left, dx: b, dy: 0pt, line(start: (0pt, 0pt), end: (0pt, ml), stroke: st))
    // Oben rechts
    place(top + right, dx: 0pt, dy: b, line(length: ml, stroke: st))
    place(top + right, dx: -b, dy: 0pt, line(start: (0pt, 0pt), end: (0pt, ml), stroke: st))
    // Unten links
    place(bottom + left, dx: 0pt, dy: -b, line(length: ml, stroke: st))
    place(bottom + left, dx: b, dy: 0pt, line(start: (0pt, 0pt), end: (0pt, -ml), stroke: st))
    // Unten rechts
    place(bottom + right, dx: 0pt, dy: -b, line(length: ml, stroke: st))
    place(bottom + right, dx: -b, dy: 0pt, line(start: (0pt, 0pt), end: (0pt, -ml), stroke: st))
  }
} else {
  none
}

#let din5008_bg = if margin_mode == "din5008" and (din5008_fold_marks or _has_letter) {
  context {
    if here().page() == 1 {
      if din5008_fold_marks {
        let y1 = if din5008_form == "A" { 87mm } else { 105mm }
        let y2 = if din5008_form == "A" { 192mm } else { 210mm }
        place(top + left, dx: 4mm, dy: y1, line(length: 4mm, stroke: 0.4pt + luma(140)))
        place(top + left, dx: 4mm, dy: 148.5mm, line(length: 6mm, stroke: 0.4pt + luma(120)))
        place(top + left, dx: 4mm, dy: y2, line(length: 4mm, stroke: 0.4pt + luma(140)))
      }
      if _has_letter {
        let l_logo = _letter.at("logo_path", default: "")
        let l_name = _letter.at("name", default: "")
        let l_head_h = calc.max(12mm, margin_top - 10mm)
        if l_logo != "" or l_name != "" {
          place(
            top + left,
            dx: margin_inside,
            dy: 7mm,
            block(
              width: 210mm - margin_inside - margin_outside,
              height: l_head_h,
              [
                #grid(
                  columns: (auto, 1fr),
                  column-gutter: 8mm,
                  align: (left + horizon, right + horizon),
                  [
                    #if l_logo != "" [
                      #image(l_logo, height: calc.min(18mm, l_head_h))
                    ]
                  ],
                  [
                    #if l_name != "" [
                      #text(size: 11pt, weight: "bold", fill: luma(35), l_name)
                    ]
                  ],
                )
              ],
            ),
          )
        }
      }
    }
  }
} else {
  none
}

#let _letter_guide_fg = if _has_letter and _letter_show_guide {
  context {
    if here().page() == 1 {
      let wy = if din5008_form == "A" { 27mm } else { 45mm }
      place(
        top + left,
        dx: 20mm,
        dy: wy,
        rect(
          width: 90mm,
          height: 45mm,
          fill: rgb(40, 120, 200, 10),
          stroke: (paint: rgb(40, 120, 200, 150), thickness: 0.6pt, dash: "dashed"),
        )[
          #place(
            bottom + right,
            dx: -2mm,
            dy: -1.5mm,
            text(size: 6.5pt, fill: rgb(40, 100, 180), "DIN-5008-Sichtfenster (90 × 45 mm)"),
          )
        ],
      )
    }
  }
} else {
  none
}

#let _page_fg = if _crop_marks_fg != none or _letter_guide_fg != none {
  context {
    _crop_marks_fg
    _letter_guide_fg
  }
} else {
  none
}

#let _sm_timeline_bg = if _mc_enabled {
  context {
    let p = here().page()
    let all_z = query(<sm-zeit-marker>)
    if all_z.len() > 0 {
      let on_page = all_z.filter(m => m.location().page() == p)
      let prev_z = all_z.filter(m => m.location().page() < p)
      if on_page.len() > 0 or (_mc_timeline_continue and prev_z.len() > 0) {
        let on_left = two_sided and calc.even(p)
        let line_x = if on_left {
          _eff_margin_outside + page_bleed - _mc_gutter + 1.5mm
        } else {
          _trim_w + page_bleed - _eff_margin_outside + _mc_gutter - 1.5mm
        }
        place(
          top + left,
          dx: line_x,
          dy: margin_top + page_bleed,
          line(angle: 90deg, length: _trim_h - margin_top - margin_bottom, stroke: 0.45pt + luma(165)),
        )
        if _mc_timeline_continue and on_page.len() == 0 and prev_z.len() > 0 {
          let last_val = prev_z.last().value
          let lbl_x = if on_left {
            page_bleed + calc.max(6mm, _eff_margin_outside - _mc_width - _mc_gutter)
          } else {
            _trim_w + page_bleed - _eff_margin_outside + _mc_gutter + 3mm
          }
          place(
            top + left,
            dx: lbl_x,
            dy: margin_top + page_bleed - 1mm,
            text(size: 7pt, fill: luma(110), style: "italic")[bis #last_val.jahr],
          )
        }
      }
    }
  }
} else {
  none
}

#let _sm_margin_layer = if _mc_enabled {
  context {
    let p = here().page()
    let on_left = two_sided and calc.even(p)
    let base_x = if on_left {
      page_bleed + calc.max(6mm, _eff_margin_outside - _mc_width - _mc_gutter)
    } else {
      _trim_w + page_bleed - _eff_margin_outside + _mc_gutter
    }
    let items = query(<sm-margin-item>).filter(m => m.location().page() == p)
    let cursor_y = margin_top + page_bleed
    for m in items {
      let val = m.value
      let anchor_y = m.location().position().y
      let extra_indent = val.at("extra_indent", default: 0mm)
      let y = if cursor_y > anchor_y { cursor_y } else { anchor_y }
      let avail_w = calc.max(18mm, _mc_width - extra_indent)
      let box_content = block(width: avail_w, breakable: false)[
        #set par(first-line-indent: 0pt, justify: false, leading: 0.45em)
        #set text(size: 7.8pt, fill: luma(55))
        #val.body
      ]
      let h = measure(box_content).height
      place(top + left, dx: base_x + extra_indent, dy: y, box_content)
      if val.at("is_zeit", default: false) {
        let dot_x = if on_left {
          _eff_margin_outside + page_bleed - _mc_gutter + 0.5mm
        } else {
          _trim_w + page_bleed - _eff_margin_outside + _mc_gutter - 2.5mm
        }
        place(
          top + left,
          dx: dot_x,
          dy: y + 0.35em,
          circle(radius: 1.1mm, fill: _hist_rubrum_col, stroke: none),
        )
      }
      cursor_y = y + h + 2.4mm
    }
  }
} else {
  none
}

#let page_bg = context {
  din5008_bg
  _sm_timeline_bg
  _sm_margin_layer
  if proof_mode == "proof" and proof_watermark {
    place(
      center + horizon,
      rotate(
        -35deg,
        text(
          size: 46pt,
          weight: "bold",
          tracking: 0.14em,
          fill: rgb(180, 40, 40, 22),
          "KORREKTURFAHNE",
        ),
      ),
    )
  }
}

#set page(
  ..page_setup,
  flipped: if page_bleed > 0pt { false } else { page_orientation == "landscape" },
  margin: page_margin,
  columns: page_columns,
  background: page_bg,
  foreground: _page_fg,
  header-ascent: 35%,
  footer-descent: 35%,
  header: context {
    let p = here().page()
    if p == 1 or header_mode == "none" or _sm_is_vakat_page(p) or _sm_is_no_header_page(p) {
      none
    } else {
      let ch_info = _sm_cur_chapter.get()
      let is_sammelband = _has_book_plan and ch_info.authors != ""
      let label_txt = if is_sammelband and two_sided {
        if calc.even(p) { ch_info.authors } else if ch_info.title != "" { ch_info.title } else { doc_title }
      } else if header_mode == "title" {
        doc_title
      } else if header_mode == "section" {
        if ch_info.title != "" {
          ch_info.title
        } else {
          let prev = query(selector(heading.where(level: 1)).before(here()))
          if prev.len() > 0 { prev.last().body } else { doc_title }
        }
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
    let fmt = _sm_num_fmt.get()
    if _sm_is_vakat_page(p) {
      none
    } else if _has_letter and _letter_footer_cols.len() > 0 {
      set text(size: 7.5pt, fill: luma(90))
      line(length: 100%, stroke: 0.4pt + luma(185))
      v(2pt)
      grid(
        columns: (1fr,) * _letter_footer_cols.len(),
        column-gutter: 5mm,
        .._letter_footer_cols.map(c => c),
      )
      if fmt != "none" and (p > 1 or page_num_first) {
        let disp = numbering(fmt, ..counter(page).get())
        place(bottom + right, text(size: 8.5pt, fill: luma(75), [#disp]))
      }
    } else if fmt == "none" or (p == 1 and not page_num_first) {
      none
    } else {
      let is_html = if "target" in std { target() == "html" } else { false }
      let raw_disp = numbering(fmt, ..counter(page).get())
      let disp = if _sk_framed_nums {
        [#text(fill: _sk_accent_col)[⟨ ]#raw_disp#text(fill: _sk_accent_col)[ ⟩]]
      } else {
        [#raw_disp]
      }
      let num_node = if page_num_pos == "bottom-center" {
        align(center, text(size: 9pt, fill: luma(75), disp))
      } else if page_num_pos == "bottom-right" {
        align(right, text(size: 9pt, fill: luma(75), disp))
      } else if page_num_pos == "bottom-outer" {
        let f_align = if two_sided and calc.even(p) { left } else { right }
        align(f_align, text(size: 9pt, fill: luma(75), disp))
      } else {
        none
      }
      if is_html {
        num_node
      } else {
        let corner_svg = if _sk_mirror_corners { _sm_sk_elem("corner") } else { none }
        let prog_svg = if _sk_footer_progress { _sm_sk_elem("footer_progress") } else { none }
        let total_pages = calc.max(1, counter(page).final().first())
        let ratio = if total_pages > 1 { calc.min(1.0, calc.max(0.0, (p - 1) / (total_pages - 1))) } else { 0.0 }
        box(width: 100%, [
          #if prog_svg != none [
            #place(top + left, dy: -6pt, dx: ratio * 94%, image(_sm_sk_svg_bytes(prog_svg, false), height: 8pt))
          ] else if _sk_footer_progress [
            #place(top + left, dy: -5pt, dx: ratio * 95%, text(size: 6pt, fill: _sk_accent_col)[◆])
          ]
          #if corner_svg != none [
            #if two_sided and calc.even(p) [
              #place(bottom + left, dx: -2pt, scale(x: 100%, y: -100%, origin: center, image(_sm_sk_svg_bytes(corner_svg, false), height: 11pt)))
            ] else [
              #place(bottom + right, dx: 2pt, scale(x: -100%, y: -100%, origin: center, image(_sm_sk_svg_bytes(corner_svg, false), height: 11pt)))
            ]
          ]
          #num_node
        ])
      }
    }
  },
)

#set columns(gutter: page_column_gutter)

// --- 5. Grundtypografie & Mikrotypografie ---
#set text(
  font: eff_body_fonts,
  size: font_size,
  fill: if use_pure_black { cmyk(0%, 0%, 0%, 100%) } else { luma(20) },
  lang: doc_lang,
  region: if doc_lang == "de" { "DE" } else { none },
  hyphenate: true,
  number-type: if use_oldstyle_figures { "old-style" } else { "lining" },
  costs: (
    widow: 100%,
    orphan: 100%,
  ),
)

#set smartquote(enabled: true, quotes: _smartquote_for(quotes_key, doc_lang))

// In Tabellen immer tabellarische Versalziffern erzwingen
#show table: set text(number-type: "lining", number-width: "tabular")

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
  first-line-indent: if par_style == "indent" { (amount: 1.2em, all: false) } else { 0pt },
)

// --- 6. Überschriften ---
#set heading(numbering: if heading_numbering == "none" { none } else { heading_numbering })

#show heading: set align(left)
#show heading: set text(font: eff_heading_fonts, weight: "bold")
#show heading: set par(first-line-indent: 0pt, justify: false)
#show heading: set block(sticky: true)

#show heading.where(level: 1): set text(size: 1.45em)
#show heading.where(level: 1): set block(above: 1.6em, below: 0.8em)
#show heading.where(level: 1): it => {
  let _sk_ch_motif = {
    let ch_svg = if _sk_chapter_head { _sm_sk_elem("chapter_head") } else { none }
    if ch_svg != none {
      context {
        let is_html = if "target" in std { target() == "html" } else { false }
        if not is_html {
          align(center, block(below: 0.45em, image(_sm_sk_svg_bytes(ch_svg, false), height: 14pt)))
        }
      }
    }
  }
  let wrapped_it = if _sk_chapter_head and _sm_sk_elem("chapter_head") != none {
    block(breakable: false, sticky: true, [#_sk_ch_motif #it])
  } else {
    it
  }
  if not _has_book_plan {
    if chapter_start == "right" or chapter_start == "left" or chapter_start == "any" or chapter_start == "page" {
      _sm_break(chapter_start)
    }
    if fn_numbering == "chapter" {
      counter(footnote).update(0)
    }
    [#metadata(true) <sm-no-header-page>]
    [#metadata((file: "", title: _sm_content_to_plain(it.body))) <sm-chapter-page>]
    if page_columns >= 2 {
      place(top, scope: "parent", float: true, clearance: 1.0em, block(width: 100%, wrapped_it))
    } else {
      wrapped_it
    }
  } else {
    wrapped_it
  }
}

#show heading.where(level: 2): set text(size: 1.2em)
#show heading.where(level: 2): set block(above: 1.2em, below: 0.65em)

#show heading.where(level: 3): set text(size: 1.05em)
#show heading.where(level: 3): set block(above: 0.9em, below: 0.45em)

#show heading.where(level: 4): set text(size: 1.0em, style: "italic")
#show heading.where(level: 4): set block(above: 0.75em, below: 0.35em)

// Globale Bildunterschrift-Optionen (Preset / Export-Override)
#let _caption_size_map = (
  tiny: 0.7em,
  scriptsize: 0.78em,
  footnotesize: 0.82em,
  small: 0.88em,
  normal: 1.0em,
)
#show figure.caption: it => text(
  size: _caption_size_map.at(caption_size_key, default: 0.88em),
  style: if caption_italic { "italic" } else { "normal" },
  it,
)

// --- 7. Fußnoten, Tabellen, Zitate, Code ---
#set footnote(
  numbering: (..nums) => {
    if fn_numbering == "page" {
      context { str(_fn_page_ordinal(here())) }
    } else {
      numbering("1", ..nums)
    }
  },
)

#set footnote.entry(
  indent: 0pt,
  gap: if _mc_enabled and _mc_footnotes == "margin" { 0pt } else { 0.5em },
  clearance: if _mc_enabled and _mc_footnotes == "margin" { 0pt } else { 1em },
  separator: if _mc_enabled and _mc_footnotes == "margin" { none } else { line(length: 30%, stroke: 0.45pt + luma(120)) },
)

#show footnote.entry: it => context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if _mc_enabled and _mc_footnotes == "margin" and not is_html {
    none
  } else {
    let loc = it.note.location()
    let num = if fn_numbering == "page" {
      str(_fn_page_ordinal(loc))
    } else {
      numbering("1", ..counter(footnote).at(loc))
    }
    let _first_cite_num = none
    let _cites_up_to = query(selector(cite).before(loc, inclusive: true))
    if _cites_up_to.len() > 0 {
      let _cur_cite = _cites_up_to.last()
      let _same_key = _cites_up_to.filter(c => c.key == _cur_cite.key)
      if _same_key.len() > 1 {
        let _first_loc = _same_key.first().location()
        let _first_fns = query(selector(footnote).after(_first_loc, inclusive: true))
        if _first_fns.len() > 0 {
          let _fn_loc = _first_fns.first().location()
          _first_cite_num = if fn_numbering == "page" {
            str(_fn_page_ordinal(_fn_loc))
          } else {
            numbering("1", ..counter(footnote).at(_fn_loc))
          }
        }
      }
    }
    show "\u{E000}": if _first_cite_num != none [#_first_cite_num] else []
    set text(size: 0.85em)
    if fn_style == "block" {
      block(width: 100%, above: 0pt, below: 0pt)[
        #set par(justify: true, leading: 0.55em, first-line-indent: 0pt)
        #super[#num]#h(0.28em)#it.note.body
      ]
    } else if fn_style == "indent" {
      block(width: 100%, above: 0pt, below: 0pt)[
        #set par(justify: true, leading: 0.55em, first-line-indent: 1.2em)
        #super[#num]#h(0.25em)#it.note.body
      ]
    } else {
      set par(justify: true, leading: 0.55em, first-line-indent: 0pt)
      grid(
        columns: (fn_hanging_len, 1fr),
        column-gutter: 0pt,
        align: (left + top, left + top),
        [#num],
        it.note.body,
      )
    }
  }
}

#show table: set text(size: 0.92em)
#show table: set par(first-line-indent: 0pt, justify: false)
#set table(
  stroke: (x: none, y: 0.4pt + luma(180)),
  inset: (x: 0.55em, y: 0.4em),
)

// Gelabelte Blockformeln automatisch nummerieren ($ ... $ <eq:name>), ungelabelte nicht
#set math.equation(numbering: "(1)")
#show math.equation.where(block: true): it => {
  if it.numbering != none and not it.has("label") {
    counter(math.equation).update(n => calc.max(0, n - 1))
    math.equation(it.body, block: true, numbering: none)
  } else {
    it
  }
}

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

// --- 8. Optionale Titelei (nur ohne [[book]]-Bauplan) ---
#if not _has_book_plan and show_frontmatter and doc_title != "" {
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

// --- 9. Prosa-Typst-Bausteine (100 % offline, ohne #import im Manuskript) ---
#let _resolve_asset(pfad) = if pfad.starts-with("/") { pfad } else { "/" + pfad }

// Offline-Textumfluss (reines Typst, ohne @preview/wrap-it)
#let _sm_space_fn = [ ].func()
#let _sm_parbreak_fn = parbreak().func()
#let _sm_is_space(el) = el.func() == _sm_space_fn
#let _sm_is_parbreak(el) = el.func() == _sm_parbreak_fn

#let _sm_tokenize_inline(el) = {
  if el == none {
    ()
  } else if el.has("children") {
    let out = ()
    for ch in el.children {
      out += _sm_tokenize_inline(ch)
    }
    out
  } else if el.func() == text and el.has("text") {
    let parts = el.text.split(" ")
    let out = ()
    for (i, p) in parts.enumerate() {
      if i > 0 { out.push([ ]) }
      if p != "" { out.push([#p]) }
    }
    out
  } else if el.func() in (emph, strong, underline, strike, smallcaps) and el.has("body") {
    let f = el.func()
    _sm_tokenize_inline(el.body).map(tok => if _sm_is_space(tok) { tok } else { f(tok) })
  } else {
    (el,)
  }
}

#let _sm_trim_tokens(toks) = {
  let start = 0
  let end = toks.len()
  while start < end and _sm_is_space(toks.at(start)) { start += 1 }
  while end > start and _sm_is_space(toks.at(end - 1)) { end -= 1 }
  if start < end { toks.slice(start, end) } else { () }
}

#let _sm_split_paragraphs(body) = {
  let raw_items = if body.has("children") { body.children } else { (body,) }
  let paras = ()
  let cur = ()
  for item in raw_items {
    if _sm_is_parbreak(item) {
      if cur.len() > 0 {
        paras.push(cur)
        cur = ()
      }
    } else {
      cur += _sm_tokenize_inline(item)
    }
  }
  if cur.len() > 0 { paras.push(cur) }
  paras.map(p => _sm_trim_tokens(p)).filter(p => p.len() > 0)
}

#let _sm_render_paras(paras) = {
  if paras.len() == 0 { [] } else { paras.map(p => p.join()).join(parbreak()) }
}

#let wrap-content(fig, body, align: top + left, column-gutter: 4.5mm, row-gutter: 0.4em) = layout(size => {
  let is_right = align.x == right
  let fig_sz = measure(fig)
  let col_gap = column-gutter.to-absolute()
  let row_gap = row-gutter.to-absolute()
  let side_w = size.width - fig_sz.width - col_gap

  if side_w < 2.2cm {
    stack(dir: ttb, spacing: row_gap, fig, body)
  } else {
    let target_h = fig_sz.height
    let full_side_h = measure(block(width: side_w, body)).height

    let render_grid(side_content) = {
      if is_right {
        grid(
          columns: (1fr, auto),
          column-gutter: col_gap,
          align: (top + left, top + right),
          side_content,
          fig,
        )
      } else {
        grid(
          columns: (auto, 1fr),
          column-gutter: col_gap,
          align: (top + left, top + left),
          fig,
          side_content,
        )
      }
    }

    if full_side_h <= target_h + row_gap {
      render_grid(body)
    } else {
      let paras = _sm_split_paragraphs(body)
      if paras.len() == 0 {
        render_grid(body)
      } else {
        let top_paras = ()
        let split_idx = -1
        for (idx, p) in paras.enumerate() {
          let cand = top_paras + (p,)
          if measure(block(width: side_w, _sm_render_paras(cand))).height >= target_h {
            split_idx = idx
            break
          }
          top_paras.push(p)
        }
        if split_idx < 0 {
          render_grid(body)
        } else {
          let prev_h = if top_paras.len() > 0 {
            measure(block(width: side_w, _sm_render_paras(top_paras))).height
          } else { 0pt }

          if top_paras.len() > 0 and prev_h >= target_h {
            render_grid(_sm_render_paras(top_paras))
            v(row-gutter, weak: true)
            _sm_render_paras(paras.slice(split_idx))
          } else {
            let toks = paras.at(split_idx)
            let measure_prefix(k) = {
              let pref = _sm_trim_tokens(toks.slice(0, k))
              let combined = if top_paras.len() > 0 {
                [#_sm_render_paras(top_paras)#parbreak()#pref.join()]
              } else {
                pref.join()
              }
              measure(block(width: side_w, combined)).height
            }
            let lo = 1
            let hi = toks.len()
            while lo < hi {
              let mid = calc.quo(lo + hi, 2)
              if measure_prefix(mid) >= target_h { hi = mid } else { lo = mid + 1 }
            }
            let line_h = measure_prefix(lo)
            let lo2 = lo
            let hi2 = toks.len()
            while lo2 < hi2 {
              let mid = calc.quo(lo2 + hi2 + 1, 2)
              if measure_prefix(mid) <= line_h { lo2 = mid } else { hi2 = mid - 1 }
            }
            let top_part = _sm_trim_tokens(toks.slice(0, lo2))
            let rem_part = _sm_trim_tokens(toks.slice(lo2))
            let tail_paras = paras.slice(split_idx + 1)
            let top_split = if rem_part.len() > 0 and par.justify {
              [#top_part.join()#linebreak(justify: true)]
            } else {
              top_part.join()
            }
            let side_content = if top_paras.len() > 0 {
              [#_sm_render_paras(top_paras)#parbreak()#top_split]
            } else {
              top_split
            }
            render_grid(side_content)
            if rem_part.len() > 0 {
              block(
                width: 100%,
                above: par.leading,
                below: if tail_paras.len() > 0 { par.spacing } else { 0pt },
              )[
                #set par(first-line-indent: 0pt)
                #rem_part.join()
              ]
              if tail_paras.len() > 0 { _sm_render_paras(tail_paras) }
            } else if tail_paras.len() > 0 {
              v(row_gap, weak: true)
              _sm_render_paras(tail_paras)
            }
          }
        }
      }
    }
  }
})

#let _sm_vollbild_overlay(body, box_position, box_stil) = {
  let safe = 14mm
  let is_band = box_position == "unten-band"
  let box_align = if box_position == "oben-links" {
    top + left
  } else if box_position == "oben-rechts" {
    top + right
  } else if box_position == "mitte" {
    center + horizon
  } else if box_position == "unten-rechts" {
    bottom + right
  } else if is_band {
    bottom + left
  } else {
    bottom + left
  }

  let fg = if box_stil == "dunkel" { luma(248) } else { luma(22) }
  let bg = if box_stil == "dunkel" {
    rgb(20, 20, 24, 212)
  } else if box_stil == "rahmen" {
    rgb(255, 255, 255, 202)
  } else {
    rgb(255, 255, 255, 224)
  }
  let stroke_val = if box_stil == "rahmen" { 1.2pt + luma(35) } else { none }

  let styled_body = block(
    width: if is_band { 100% } else { auto },
    inset: if is_band { (x: safe, y: 8mm) } else { (x: 11pt, y: 9pt) },
    radius: if is_band { 0pt } else { 2pt },
    fill: bg,
    stroke: stroke_val,
  )[
    #set text(fill: fg)
    #set par(first-line-indent: 0pt, justify: false)
    #show heading: set text(fill: fg)
    #body
  ]

  if is_band {
    place(bottom + left, block(width: 100%, styled_body))
  } else {
    let dx_val = if box_position == "oben-links" or box_position == "unten-links" {
      safe
    } else if box_position == "oben-rechts" or box_position == "unten-rechts" {
      -safe
    } else {
      0pt
    }
    let dy_val = if box_position == "oben-links" or box_position == "oben-rechts" {
      safe
    } else if box_position == "unten-links" or box_position == "unten-rechts" {
      -safe
    } else {
      0pt
    }
    place(
      box_align,
      dx: dx_val,
      dy: dy_val,
      block(width: if box_position == "mitte" { 72% } else { 58% }, styled_body),
    )
  }
}

// Ganz- & halbseitiges Vollbild mit Vakat-Steuerung & Overlay-Textbox (Spec 016)
#let vollbild(
  pfad,
  seite: "auto",
  hoehe: 100%,
  position: "oben",
  beschnitt: true,
  danach: "auto",
  box_position: "unten-links",
  box_stil: "hell",
  ..body_args
) = {
  let body = if body_args.pos().len() > 0 { body_args.pos().at(0) } else { none }
  let is_full = type(hoehe) == ratio and hoehe >= 100%

  if is_full {
    if seite == "links" {
      _sm_break("left")
    } else if seite == "rechts" {
      _sm_break("right")
    } else {
      pagebreak(weak: true)
    }
    let b = if beschnitt { page_bleed } else { 0pt }
    page(margin: 0pt, header: none, footer: none, columns: 1, background: none)[
      #box(width: 100%, height: 100%)[
        #metadata((path: pfad, mode: "full")) <sm-fullscreen-page>
        #place(
          top + left,
          dx: -b,
          dy: -b,
          image(
            _resolve_asset(pfad),
            width: 100% + 2 * b,
            height: 100% + 2 * b,
            fit: "cover",
          ),
        )
        #if body != none {
          _sm_vollbild_overlay(body, box_position, box_stil)
        }
      ]
    ]
    if danach == "vakat" {
      page(margin: 0pt, header: none, footer: none, columns: 1, background: none)[
        #box(width: 100%, height: 100%)[#metadata(true) <sm-vakat-page>]
      ]
    }
  } else {
    let float_pos = if position == "unten" { bottom } else { top }
    place(
      float_pos,
      scope: "parent",
      float: true,
      clearance: 1.2em,
      context {
        let is_html = if "target" in std { target() == "html" } else { false }
        if is_html {
          figure(image(_resolve_asset(pfad), width: 100%))
          if body != none { body }
        } else {
          [#metadata((path: pfad, mode: "half")) <sm-fullscreen-page>]
          if position == "oben" {
            [#metadata(true) <sm-no-header-page>]
          }
          let m = _sm_page_margins_at(here().page())
          let b = if beschnitt { page_bleed } else { 0pt }
          let h_len = if type(hoehe) == ratio {
            page.height * hoehe
          } else if type(hoehe) == length {
            hoehe
          } else {
            page.height * 0.45
          }
          pad(
            left: -(m.left + b),
            right: -(m.right + b),
            top: if position == "oben" { -(margin_top + b) } else { 0pt },
            bottom: if position == "unten" { -(margin_bottom + b) } else { 0pt },
            block(width: 100%, height: h_len + b, clip: true)[
              #image(_resolve_asset(pfad), width: 100%, height: 100%, fit: "cover")
              #if body != none {
                _sm_vollbild_overlay(body, box_position, box_stil)
              }
            ],
          )
        }
      },
    )
  }
}

#let bild(
  pfad,
  breite: 60%,
  hoehe: auto,
  ausrichtung: "mitte",
  text: none,
  unterschrift: none,
  ausbruch: none,
  beschnitt: true,
  spalten: "auto",
) = {
  let cap = if unterschrift != none { unterschrift } else { text }
  let img_fit = if hoehe != auto { "cover" } else { "contain" }
  let render_fig() = context {
    let is_html = if "target" in std { target() == "html" } else { false }
    if is_html {
      figure(image(_resolve_asset(pfad), width: 100%), caption: cap)
    } else if ausbruch == "aussen" {
      let p = here().page()
      let ext = calc.max(0pt, margin_outside - 5mm)
      let is_left_page = two_sided and calc.even(p)
      let img_el = pad(
        left: if is_left_page { -ext } else { 0pt },
        right: if is_left_page { 0pt } else { -ext },
        image(_resolve_asset(pfad), width: 100%, height: hoehe, fit: img_fit),
      )
      figure(img_el, kind: image, supplement: [Abbildung], caption: cap)
    } else if ausbruch == "rand" {
      let m = _sm_page_margins_at(here().page())
      let b = if beschnitt { page_bleed } else { 0pt }
      let img_el = pad(
        left: -(m.left + b),
        right: -(m.right + b),
        image(_resolve_asset(pfad), width: 100%, height: hoehe, fit: img_fit),
      )
      figure(img_el, kind: image, supplement: [Abbildung], caption: cap)
    } else {
      let fig = figure(
        image(_resolve_asset(pfad), width: breite, height: hoehe, fit: img_fit),
        caption: cap,
      )
      if ausrichtung == "links" {
        align(left, fig)
      } else if ausrichtung == "rechts" {
        align(right, fig)
      } else {
        align(center, fig)
      }
    }
  }

  if spalten == "alle" {
    place(top, scope: "parent", float: true, clearance: 1.2em, block(width: 100%, render_fig()))
  } else {
    render_fig()
  }
}

#let bildreihe(..eintraege) = {
  let items = eintraege.pos().map(item => {
    if type(item) == array {
      let p = item.at(0)
      let cap = if item.len() > 1 { item.at(1) } else { none }
      (path: p, caption: cap)
    } else {
      (path: str(item), caption: none)
    }
  })
  if items.len() == 0 {
    none
  } else {
    context {
      let is_html = if "target" in std { target() == "html" } else { false }
      if is_html {
        for it in items {
          figure(image(_resolve_asset(it.path)), caption: it.caption)
        }
      } else {
        block(width: 100%, above: 1em, below: 1em)[
          #set par(first-line-indent: 0pt)
          #grid(
            columns: (1fr,) * items.len(),
            column-gutter: 1em,
            align: top + center,
            ..items.map(it => figure(image(_resolve_asset(it.path), width: 100%), caption: it.caption)),
          )
        ]
      }
    }
  }
}

#let umfluss(pfad, seite: "links", breite: 35%, text: none, body) = {
  context {
    let is_html = if "target" in std { target() == "html" } else { false }
    let in_two_cols = _sm_active_cols.get() >= 2
    if is_html or in_two_cols {
      figure(image(_resolve_asset(pfad), width: 100%), caption: text)
      body
    } else {
      let fig = block(
        width: breite,
        {
          set par(first-line-indent: 0pt)
          figure(image(_resolve_asset(pfad), width: 100%), caption: text)
        },
      )
      wrap-content(
        fig,
        body,
        align: if seite == "rechts" { top + right } else { top + left },
      )
    }
  }
}

#let spaltenumbruch = colbreak()

#let zweispaltig(abstand: 5mm, linie: false, body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    body
  } else {
    let g = _parse_len(abstand, 5mm)
    let cols_body = {
      _sm_active_cols.update(2)
      columns(2, gutter: g, body)
      _sm_active_cols.update(page_columns)
    }
    if linie {
      layout(sz => {
        let measured = measure(block(width: sz.width, cols_body))
        if measured.height <= sz.height {
          block(width: 100%)[
            #place(
              top + center,
              line(start: (0pt, 0pt), end: (0pt, measured.height), stroke: 0.4pt + luma(175)),
            )
            #cols_body
          ]
        } else {
          cols_body
        }
      })
    } else {
      cols_body
    }
  }
}

#let _sm_table_align_token(tok) = {
  let raw = str(tok)
  if raw == "center" or raw == "mitte" or raw == "c" {
    center
  } else if raw == "right" or raw == "rechts" or raw == "r" {
    right
  } else {
    left
  }
}

#let _sm_table_align(spec, idx) = {
  if spec == none {
    left
  } else if type(spec) == array {
    if spec.len() == 0 {
      left
    } else {
      let raw = if idx < spec.len() { spec.at(idx) } else { spec.last() }
      _sm_table_align_token(raw)
    }
  } else {
    let raw = str(spec)
    let is_compact = raw.len() > 1 and raw.clusters().all(ch => ch == "l" or ch == "c" or ch == "r")
    if is_compact {
      let chars = raw.clusters()
      _sm_table_align_token(chars.at(calc.min(idx, chars.len() - 1)))
    } else {
      _sm_table_align_token(raw)
    }
  }
}

#let _sm_norm_table_border(raw) = {
  if raw == auto or raw == none {
    let d = lower(str(_tbl_border))
    if d == "grid" { "gitter" } else { d }
  } else {
    let s = lower(str(raw).trim())
    if s == "" or s == "default" {
      let d = lower(str(_tbl_border))
      if d == "grid" { "gitter" } else { d }
    } else if s == "grid" {
      "gitter"
    } else {
      s
    }
  }
}

#let _sm_norm_table_zebra(raw) = {
  if raw == auto or raw == none {
    lower(str(_tbl_zebra))
  } else if type(raw) == bool {
    if raw { "rows" } else { "none" }
  } else {
    let s = lower(str(raw).trim())
    if s == "rows" or s == "cols" or s == "none" { s } else { lower(str(_tbl_zebra)) }
  }
}

#let _sm_table_density_inset(density) = {
  let d = lower(str(density))
  if d == "compact" {
    (x: 5pt, y: 3.5pt)
  } else if d == "airy" {
    (x: 9pt, y: 7pt)
  } else {
    (x: 7pt, y: 5pt)
  }
}

#let _sm_table_stroke(stil, col_count, sw_len: none) = {
  let grid_w = if sw_len != none { sw_len } else { 0.5pt }
  let inner_w = if sw_len != none { sw_len } else { 0.4pt }
  let mid_w = if sw_len != none { sw_len * 1.3 } else { 0.65pt }
  let outer_w = if sw_len != none { sw_len * 1.8 } else { 1.0pt }
  if stil == "gitter" {
    grid_w + luma(160)
  } else if stil == "aussen" {
    (x, y) => (
      left: if x == 0 { outer_w * 0.8 + luma(90) } else { none },
      right: if x == col_count - 1 { outer_w * 0.8 + luma(90) } else { none },
      top: none,
      bottom: inner_w + luma(195),
    )
  } else if stil == "horizontal" {
    (x, y) => (
      top: none,
      bottom: inner_w + luma(195),
      left: none,
      right: none,
    )
  } else if stil == "minimal" {
    (x, y) => (
      top: none,
      bottom: inner_w + luma(220),
      left: none,
      right: none,
    )
  } else {
    // booktabs & none
    none
  }
}

#let _sm_table_columns(col_count, breiten, full_width: true) = {
  let n = calc.max(1, col_count)
  let fill_tok = if full_width { 1fr } else { auto }
  if breiten == none {
    (fill_tok,) * n
  } else if type(breiten) == array {
    let mapped = breiten.map(b => _parse_ratio_or_len(b, fill_tok))
    if mapped.len() == 0 {
      (fill_tok,) * n
    } else if mapped.len() < n {
      mapped + (fill_tok,) * (n - mapped.len())
    } else if mapped.len() > n {
      mapped.slice(0, n)
    } else {
      mapped
    }
  } else {
    let one = _parse_ratio_or_len(breiten, fill_tok)
    if n <= 1 {
      (one,)
    } else if one == auto or type(one) == fraction {
      (one,) * n
    } else {
      (one,) + (fill_tok,) * (n - 1)
    }
  }
}

#let _sm_count_table_slots(items) = {
  let slots = 0
  for item in items {
    if type(item) == content {
      let fn = item.func()
      if fn == table.hline or fn == table.vline {
        continue
      }
      if fn == table.cell {
        let cf = item.fields()
        slots += cf.at("colspan", default: 1) * cf.at("rowspan", default: 1)
      } else if fn == table.header or fn == table.footer {
        slots += _sm_count_table_slots(item.children)
      } else {
        slots += 1
      }
    } else {
      slots += 1
    }
  }
  slots
}

#let _sm_apply_header_bold(n, body) = {
  if n <= 0 {
    body
  } else {
    show table.cell.where(y: n - 1): set text(weight: "bold")
    _sm_apply_header_bold(n - 1, body)
  }
}

#let _sm_inject_header_rule(children, mid_stroke) = {
  children.map(ch => {
    if type(ch) == content and ch.func() == table.header {
      let hf = ch.fields()
      let h_children = if "children" in hf { hf.remove("children") } else { () }
      if mid_stroke != none {
        table.header(..hf, ..h_children, table.hline(stroke: mid_stroke))
      } else {
        table.header(..hf, ..h_children)
      }
    } else {
      ch
    }
  })
}

#let _sm_analyze_table_cells(pos_cells, col_count, target_hdr, mid_stroke) = {
  let ncols = calc.max(1, col_count)
  let has_existing_header = pos_cells.any(it => type(it) == content and it.func() == table.header)
  if has_existing_header {
    let h_slots = 0
    for ch in pos_cells {
      if type(ch) == content and ch.func() == table.header {
        h_slots += _sm_count_table_slots(ch.children)
      }
    }
    let total_slots = _sm_count_table_slots(pos_cells)
    let h_rows = calc.max(1, int(calc.round(h_slots / ncols)))
    let total_rows = calc.max(h_rows, int(calc.round(total_slots / ncols)))
    let out_children = _sm_inject_header_rule(pos_cells, mid_stroke)
    (h_rows: h_rows, total_rows: total_rows, children: out_children)
  } else {
    let occupied = (:)
    let r = 0
    let c = 0
    let max_row = 0
    let crosses = false
    let header_items = ()
    let body_items = ()
    let eff_target = calc.max(0, calc.min(4, int(target_hdr)))

    for item in pos_cells {
      if type(item) == content and (item.func() == table.hline or item.func() == table.vline) {
        body_items.push(item)
        continue
      }
      while str(r) + "," + str(c) in occupied {
        c += 1
        if c >= ncols {
          r += 1
          c = 0
        }
      }
      let cs = 1
      let rs = 1
      if type(item) == content and item.func() == table.cell {
        let cf = item.fields()
        cs = calc.max(1, cf.at("colspan", default: 1))
        rs = calc.max(1, cf.at("rowspan", default: 1))
      }
      if eff_target > 0 and r < eff_target and r + rs > eff_target {
        crosses = true
      }
      for dr in range(rs) {
        for dc in range(cs) {
          occupied.insert(str(r + dr) + "," + str(c + dc), true)
        }
      }
      max_row = calc.max(max_row, r + rs)
      if eff_target > 0 and r < eff_target {
        header_items.push(item)
      } else {
        body_items.push(item)
      }
      c += cs
      if c >= ncols {
        r += 1
        c = 0
      }
    }

    if eff_target > 0 and not crosses and header_items.len() > 0 {
      let h_rows = calc.min(eff_target, max_row)
      let hdr_el = if mid_stroke != none {
        table.header(..header_items, table.hline(stroke: mid_stroke))
      } else {
        table.header(..header_items)
      }
      (h_rows: h_rows, total_rows: max_row, children: (hdr_el, ..body_items))
    } else {
      (h_rows: 0, total_rows: max_row, children: pos_cells)
    }
  }
}

#let _sm_render_styled_table(
  eff_cols,
  col_count,
  eff_align,
  eff_border,
  eff_zebra,
  header_fill,
  zebra_fill,
  eff_density,
  sw_len,
  eff_caption_pos,
  eff_footer_hl,
  titel,
  target_hdr,
  pos_cells,
  named_args,
) = {
  let mid_w = if sw_len != none { sw_len * 1.3 } else { 0.65pt }
  let outer_w = if sw_len != none { sw_len * 1.8 } else { 1.0pt }
  let mid_stroke = if eff_border == "booktabs" {
    mid_w + luma(80)
  } else if eff_border == "horizontal" {
    mid_w + luma(90)
  } else if eff_border == "aussen" {
    mid_w + luma(110)
  } else if eff_border == "minimal" {
    mid_w + luma(120)
  } else {
    none
  }

  let analyzed = _sm_analyze_table_cells(pos_cells, col_count, target_hdr, mid_stroke)
  let h_rows = analyzed.h_rows
  let total_rows = analyzed.total_rows
  let styled_children = analyzed.children

  if eff_border == "booktabs" or eff_border == "horizontal" or eff_border == "aussen" {
    styled_children = (
      table.hline(y: 0, stroke: outer_w + luma(50)),
      ..styled_children,
      table.hline(stroke: outer_w + luma(50)),
    )
  }

  let has_footer_hl = eff_footer_hl and total_rows > h_rows and total_rows >= 2
  let footer_fill = if header_fill != none { header_fill } else { zebra_fill }

  let eff_fill = (x, y) => {
    if y < h_rows and header_fill != none {
      header_fill
    } else if has_footer_hl and y == total_rows - 1 and footer_fill != none {
      footer_fill
    } else if eff_zebra == "rows" and y >= h_rows and calc.odd(y - h_rows) and zebra_fill != none {
      zebra_fill
    } else if eff_zebra == "cols" and calc.odd(x) and zebra_fill != none {
      zebra_fill
    } else {
      none
    }
  }

  let tbl = table(
    columns: eff_cols,
    align: eff_align,
    stroke: _sm_table_stroke(eff_border, col_count, sw_len: sw_len),
    fill: eff_fill,
    inset: _sm_table_density_inset(eff_density),
    ..named_args,
    ..styled_children,
  )

  let styled_tbl = _sm_apply_header_bold(
    h_rows,
    if has_footer_hl {
      show table.cell.where(y: total_rows - 1): set text(weight: "bold")
      tbl
    } else {
      tbl
    },
  )

  let wrapped = block(
    width: 100%,
    breakable: true,
    above: 0.7em,
    below: 0.9em,
    styled_tbl,
  )

  if titel != none and titel != "" {
    show figure.where(kind: table): set figure.caption(
      position: if eff_caption_pos == "bottom" { bottom } else { top },
    )
    figure(kind: table, caption: titel, wrapped)
  } else {
    wrapped
  }
}

#let tabelle(
  columns: auto,
  breiten: none,
  ausrichtung: none,
  stil: auto,
  zebra: auto,
  kopfzeilen: 1,
  fusszeile: auto,
  kopf_farbe: auto,
  zebra_farbe: auto,
  dichte: auto,
  strichstaerke: auto,
  titel_pos: auto,
  volle_breite: auto,
  fuss_hervorheben: auto,
  titel: none,
  ..cells,
) = {
  let col_count = if type(columns) == int {
    columns
  } else if type(columns) == array {
    columns.len()
  } else if type(breiten) == array and breiten.len() > 0 {
    breiten.len()
  } else {
    2
  }
  let eff_border = _sm_norm_table_border(stil)
  let eff_zebra = _sm_norm_table_zebra(zebra)
  let eff_header_bg = if kopf_farbe == auto { _tbl_header_bg } else { kopf_farbe }
  let eff_zebra_bg = if zebra_farbe == auto { _tbl_zebra_bg } else { zebra_farbe }
  let eff_density = if dichte == auto { _tbl_density } else { str(dichte) }
  let eff_sw_raw = if strichstaerke == auto { _tbl_stroke_width } else { strichstaerke }
  let eff_caption_pos = if titel_pos == auto { _tbl_caption_pos } else { lower(str(titel_pos)) }
  let eff_full_width = _sm_as_bool(volle_breite, _tbl_full_width)
  let eff_footer_hl = if fusszeile != auto {
    _sm_as_bool(fusszeile, _tbl_footer_hl)
  } else if fuss_hervorheben != auto {
    _sm_as_bool(fuss_hervorheben, _tbl_footer_hl)
  } else {
    _tbl_footer_hl
  }

  let sw_len = if eff_sw_raw == none or eff_sw_raw == "" { none } else { _parse_len(eff_sw_raw, none) }
  let header_fill = _sm_parse_opt_color(eff_header_bg)
  let zebra_fill = _sm_parse_opt_color(eff_zebra_bg)

  let eff_cols = if breiten != none {
    _sm_table_columns(col_count, breiten, full_width: eff_full_width)
  } else if type(columns) == array {
    columns
  } else if eff_full_width {
    (1fr,) * calc.max(1, col_count)
  } else {
    (auto,) * calc.max(1, col_count)
  }
  let eff_align = if ausrichtung != none {
    (x, y) => _sm_table_align(ausrichtung, x)
  } else {
    auto
  }

  _sm_render_styled_table(
    eff_cols,
    col_count,
    eff_align,
    eff_border,
    eff_zebra,
    header_fill,
    zebra_fill,
    eff_density,
    sw_len,
    eff_caption_pos,
    eff_footer_hl,
    titel,
    kopfzeilen,
    cells.pos(),
    cells.named(),
  )
}

#let csv-tabelle(
  pfad,
  titel: none,
  trenner: ";",
  spalten: "auto",
  breiten: none,
  ausrichtung: none,
  stil: auto,
  zebra: auto,
  kopf_farbe: auto,
  zebra_farbe: auto,
  dichte: auto,
  strichstaerke: auto,
  titel_pos: auto,
  volle_breite: auto,
  fuss_hervorheben: auto,
) = {
  let rows = csv(_resolve_asset(pfad), delimiter: trenner)
  if rows.len() == 0 {
    none
  } else {
    let col_count = rows.at(0).len()
    let header_cells = rows.at(0).map(c => [*#c*])
    let body_cells = if rows.len() > 1 {
      rows.slice(1).map(row => {
        if row.len() < col_count { row + ("",) * (col_count - row.len()) } else { row.slice(0, col_count) }
      }).flatten()
    } else {
      ()
    }

    let eff_border = _sm_norm_table_border(stil)
    let eff_zebra = _sm_norm_table_zebra(zebra)
    let eff_header_bg = if kopf_farbe == auto { _tbl_header_bg } else { kopf_farbe }
    let eff_zebra_bg = if zebra_farbe == auto { _tbl_zebra_bg } else { zebra_farbe }
    let eff_density = if dichte == auto { _tbl_density } else { str(dichte) }
    let eff_sw_raw = if strichstaerke == auto { _tbl_stroke_width } else { strichstaerke }
    let eff_caption_pos = if titel_pos == auto { _tbl_caption_pos } else { lower(str(titel_pos)) }
    let eff_full_width = _sm_as_bool(volle_breite, _tbl_full_width)
    let eff_footer_hl = _sm_as_bool(fuss_hervorheben, _tbl_footer_hl)

    let sw_len = if eff_sw_raw == none or eff_sw_raw == "" { none } else { _parse_len(eff_sw_raw, none) }
    let header_fill = _sm_parse_opt_color(eff_header_bg)
    let zebra_fill = _sm_parse_opt_color(eff_zebra_bg)

    let eff_cols = if breiten != none {
      _sm_table_columns(col_count, breiten, full_width: eff_full_width)
    } else if eff_full_width {
      (1fr,) * calc.max(1, col_count)
    } else {
      (auto,) * calc.max(1, col_count)
    }
    let eff_align = if ausrichtung != none {
      (x, y) => _sm_table_align(ausrichtung, x)
    } else {
      auto
    }

    let fig = _sm_render_styled_table(
      eff_cols,
      col_count,
      eff_align,
      eff_border,
      eff_zebra,
      header_fill,
      zebra_fill,
      eff_density,
      sw_len,
      eff_caption_pos,
      eff_footer_hl,
      titel,
      1,
      (table.header(..header_cells), ..body_cells),
      (:),
    )
    if spalten == "alle" {
      place(top, scope: "parent", float: true, clearance: 1.2em, block(width: 100%, fig))
    } else {
      fig
    }
  }
}

// Relative Schriftgrößen-Stufen (verbindliche LaTeX-Nomenklatur) & Sperrsatz
#let tiny(body) = text(size: 0.7em, body)
#let scriptsize(body) = text(size: 0.78em, body)
#let footnotesize(body) = text(size: 0.82em, body)
#let small(body) = text(size: 0.88em, body)
#let large(body) = text(size: 1.18em, body)
#let Large(body) = text(size: 1.38em, body)
#let LARGE(body) = text(size: 1.6em, body)
#let huge(body) = text(size: 1.85em, body)
#let Huge(body) = text(size: 2.1em, body)
#let gesperrt(body) = {
  if _hist_keep_zwangslig {
    show regex("(ch|ck|tz|st|CH|CK|TZ|ST)"): it => box(text(tracking: 0pt, it))
    text(tracking: _hist_gesperrt_tracking, body)
  } else {
    text(tracking: _hist_gesperrt_tracking, body)
  }
}

// --- 9b. Spec 024: Tufte-Marginalien, Randglossar & Historischer Satz ---
#set text(historical-ligatures: _hist_ligatures)

#let _sm_margin_cursor = state("sm-margin-cursor", (page: 0, y: 0pt))
#let _sm_alinea_counter = counter("sm-alinea")

#let _sm_margin_col_x(on_left) = if on_left {
  page_bleed + calc.max(6mm, _eff_margin_outside - _mc_width - _mc_gutter)
} else {
  _trim_w + page_bleed - _eff_margin_outside + _mc_gutter
}

// Platziert Rand-Inhalte im Außenrand per seitenweisem Single-Pass-Query (konvergenzfrei).
#let _sm_place_margin(body, extra_indent: 0mm, is_zeit: false) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    text(size: 0.85em, fill: luma(80))[ (#body)]
  } else if _mc_enabled {
    [#metadata((body: body, extra_indent: extra_indent, is_zeit: is_zeit)) <sm-margin-item>]
  } else {
    footnote(body)
  }
}

// Sidenotes: Normale #footnote[...] wandern im Tufte-Modus automatisch in den Außenrand.
#show footnote: it => context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if _mc_enabled and _mc_footnotes == "margin" and not is_html {
    let loc = here()
    let num = if fn_numbering == "page" {
      str(_fn_page_ordinal(loc))
    } else {
      numbering("1", ..counter(footnote).at(loc))
    }
    box(super(text(size: 0.72em, num)))
    _sm_place_margin([#super(text(weight: "bold", num))#h(0.25em)#it.body])
  } else {
    it
  }
}

#let rand(body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    text(size: 0.8em, fill: luma(90), style: "italic")[\[ #body \]]
  } else {
    _sm_place_margin(text(style: "italic", body))
  }
}

#let randbild(pfad, text: none, breite: 100%) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let inner = {
    image(pfad, width: breite)
    if text != none {
      v(0.25em)
      text(size: 0.9em, style: "italic", text)
    }
  }
  if is_html {
    figure(image(pfad, width: 45%), caption: text)
  } else {
    _sm_place_margin(inner)
  }
}

#let zeit(jahr, ..args) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let desc = if args.pos().len() > 0 { args.pos().at(0) } else { "" }
  if is_html {
    [*#jahr*#if desc != "" [ — #desc] ]
  } else {
    [#metadata((jahr: str(jahr), text: str(desc))) <sm-zeit-marker>]
    if _mc_enabled {
      _sm_place_margin(
        [*#jahr*#if desc != "" [#linebreak()#desc]],
        extra_indent: 3.5mm,
        is_zeit: true,
      )
    } else {
      [*#jahr*#if desc != "" [ (#desc)] ]
    }
  }
}

#let _sm_lookup_margin_glossary(begriff) = {
  let key = lower(str(begriff).trim())
  for item in _margin_glossary {
    if lower(str(item.at("begriff", default: "")).trim()) == key {
      return item
    }
    for syn in item.at("synonyme", default: ()) {
      if lower(str(syn).trim()) == key {
        return item
      }
    }
  }
  none
}

#let glossar(begriff, text: none) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let found = _sm_lookup_margin_glossary(begriff)
  let title = if found != none { str(found.at("begriff", default: begriff)) } else { str(begriff) }
  let defn = if text != none {
    text
  } else if found != none {
    str(found.at("kurz", default: ""))
  } else {
    ""
  }
  if defn == "" {
    none
  } else if is_html {
    footnote([*#title:* #defn])
  } else if _mc_enabled {
    _sm_place_margin([*#title*#linebreak()#defn])
  } else {
    footnote([*#title:* #defn])
  }
}

// Übergeschriebene historische Buchstaben (uͤ, uͦ, oͤ, aͤ, ů)
#let ueber(basis, oben) = box(
  baseline: 0pt,
  stack(
    dir: ttb,
    spacing: -0.22em,
    align(center, text(size: 0.56em, oben)),
    align(center, basis),
  ),
)

#show regex("[A-Za-zÄÖÜäöüßſ][\u{0363}-\u{0366}]"): it => context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    it
  } else {
    let s = it.text
    let cls = s.clusters()
    if cls.len() == 1 {
      let cps = s.codepoints()
      if cps.len() == 2 {
        let base = cps.at(0)
        let comb = cps.at(1)
        let top = if comb == "\u{0363}" { "a" }
          else if comb == "\u{0364}" { "e" }
          else if comb == "\u{0365}" { "i" }
          else { "o" }
        ueber(base, top)
      } else {
        it
      }
    } else {
      it
    }
  }
}

// Rubrizierungen & Alinea
#let rubrum(body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    strong(smallcaps(body))
  } else {
    text(fill: _hist_rubrum_col, body)
  }
}

#let rubr(ch) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    strong(ch)
  } else {
    box[
      #ch
      #place(
        center + horizon,
        line(angle: 90deg, length: 0.92em, stroke: 0.55pt + _hist_rubrum_col),
      )
    ]
  }
}

#let alinea = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    strong("¶")
  } else {
    _sm_alinea_counter.step()
    let n = _sm_alinea_counter.get().at(0)
    let col = if _hist_alinea_alt and calc.even(n) { _hist_alinea_blue_col } else { _hist_rubrum_col }
    if _hist_alinea_svg != none and str(_hist_alinea_svg).trim() != "" {
      box(baseline: 12%, image(str(_hist_alinea_svg), height: 0.95em))
    } else {
      text(fill: col, weight: "bold", "¶")
    }
  }
}

// Synoptischer Satz (Original & Übersetzung nebeneinander; HTML: untereinander)
#let synopse(links, rechts, abstand: 1.5em) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    block(above: 0.6em, below: 0.6em)[
      #links
      #v(0.4em)
      #text(style: "italic", rechts)
    ]
  } else {
    block(width: 100%, above: 0.6em, below: 0.6em)[
      #set par(first-line-indent: 0pt)
      #grid(
        columns: (1fr, 1fr),
        column-gutter: abstand,
        links,
        rechts,
      )
    ]
  }
}

// Antiqua-Wechsel in Fraktur
#let antiqua(body) = {
  let f = if _hist_antiqua_font != none and str(_hist_antiqua_font).trim() != "" {
    (str(_hist_antiqua_font).trim(), "Libertinus Serif", "Georgia")
  } else {
    ("Libertinus Serif", "Noto Serif", "Georgia")
  }
  text(font: f, body)
}

// Spitzkolumne (Cul-de-lampe am Kapitelende)
#let spitzkolumne(body) = {
  block(width: 100%, above: 1em, below: 0.8em, breakable: false)[
    #set par(justify: false, first-line-indent: 0pt)
    #align(center)[
      #set text(size: 0.92em)
      #body
    ]
  ]
}

// Manicula (Zeigehand im Außenrand)
#let _sm_manicula_default_svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 28 16'><path d='M2 6h14l1-2h2l1 2h6c1 0 1 2 0 2h-7l1 1.5c0 1-.8 1.5-1.5 1.5H13l-.5 1.5c-.3.8-1.2 1-2 .8L8 12.5H2z' fill='none' stroke='currentColor' stroke-width='1.3' stroke-linejoin='round'/></svg>"

#let manicula = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    [☞ ]
  } else if _mc_enabled {
    let svg_box = if _hist_manicula_svg != none and str(_hist_manicula_svg).trim() != "" {
      image(str(_hist_manicula_svg), width: 11mm)
    } else {
      image(bytes(_sm_manicula_default_svg.replace("currentColor", _hist_rubrum_raw)), width: 10mm)
    }
    _sm_place_margin(align(right, svg_box))
  } else {
    box(baseline: 10%, text(fill: _hist_rubrum_col, "☞"))
  }
}

// =============================================================================
// Spec 025: Wissenschafts- & Fachsatz-Erweiterungen (Module A, B, C & D)
// =============================================================================

// --- Modul A: Geistes-, Rechts- & Literaturwissenschaft ---
#let _sm_rn_counter = counter("sm-rn")
#let _sm_theorem_counter = counter("sm-theorem")

#let rn = [
  #_sm_rn_counter.step()
  #context {
    let is_html = if "target" in std { target() == "html" } else { false }
    let n = _sm_rn_counter.get().at(0)
    if is_html {
      text(size: 0.78em, fill: luma(100))[\[Rn. #n\] ]
    } else if _mc_enabled {
      _sm_place_margin(text(size: 7.2pt, fill: luma(105))[Rn. #n])
    } else {
      box(text(size: 0.75em, fill: luma(105))[\[Rn. #n\] ])
    }
  }
]

#let stelle(ref_text) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    text(size: 0.8em, fill: luma(95))[\[ #ref_text \]]
  } else if _mc_enabled {
    _sm_place_margin(text(size: 7.4pt, fill: luma(75), str(ref_text)))
  } else {
    text(size: 0.82em, fill: luma(90))[\[ #ref_text \]]
  }
}

#let rolle(name, anweisung: none, breite: 6em, stil: "smallcaps", body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let fmt_name = if stil == "italic" {
    emph(name)
  } else if stil == "bold" {
    strong(name)
  } else {
    smallcaps(name)
  }
  if is_html {
    block(above: 0.55em, below: 0.55em)[
      #strong(fmt_name)#if anweisung != none [ #text(style: "italic", size: 0.9em)[(#anweisung)]]
      #linebreak()
      #body
    ]
  } else {
    block(width: 100%, above: 0.45em, below: 0.45em, breakable: true)[
      #set par(first-line-indent: 0pt, justify: false)
      #grid(
        columns: (breite, 1fr),
        column-gutter: 0.9em,
        align: (left + top, left + top),
        [#fmt_name#if anweisung != none [#linebreak()#text(size: 0.82em, style: "italic", fill: luma(75))[(#anweisung)]]],
        body,
      )
    ]
  }
}

#let _sm_vers_lines(body) = {
  let lines = ()
  let cur = ()
  let items = if type(body) == content and body.has("children") {
    body.children
  } else {
    (body,)
  }
  for ch in items {
    if ch == [ ] {
      cur.push(ch)
    } else if type(ch) == content and (ch.func() == linebreak or ch.func() == parbreak) {
      if cur.len() > 0 {
        lines.push(cur.join())
        cur = ()
      }
    } else {
      cur.push(ch)
    }
  }
  if cur.len() > 0 { lines.push(cur.join()) }
  lines
}

#let vers(zaehlen: 0, einzug: 1.5em, body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let lines = _sm_vers_lines(body)
  if is_html {
    block(above: 0.6em, below: 0.6em, inset: (left: 1.2em))[#body]
  } else if zaehlen > 0 and lines.len() > 0 {
    block(width: 100%, above: 0.6em, below: 0.6em)[
      #set par(first-line-indent: 0pt, justify: false, leading: 0.55em)
      #for (idx, ln) in lines.enumerate() {
        let nr = idx + 1
        grid(
          columns: (1fr, 2em),
          column-gutter: 0.6em,
          pad(left: einzug)[#h(-einzug)#ln],
          align(right, if calc.rem(nr, zaehlen) == 0 {
            text(size: 7.2pt, fill: luma(105), str(nr))
          } else { none }),
        )
        if idx + 1 < lines.len() { v(0.2em) }
      }
    ]
  } else {
    block(width: 100%, above: 0.6em, below: 0.6em, inset: (left: einzug))[
      #set par(first-line-indent: -einzug, justify: false, leading: 0.55em)
      #body
    ]
  }
}

#let glosse(..paare) = {
  let items = paare.pos()
  let out = ()
  for p in items {
    if type(p) == array and p.len() >= 2 {
      let top = p.at(0)
      let mid = p.at(1)
      let bot = if p.len() >= 3 { p.at(2) } else { none }
      out.push(box(
        baseline: 0pt,
        inset: (right: 0.65em, bottom: 0.35em),
        stack(
          dir: ttb,
          spacing: 0.16em,
          text(weight: "medium", str(top)),
          text(size: 0.78em, fill: luma(65), style: "italic", str(mid)),
          ..if bot != none { (text(size: 0.76em, fill: luma(40), str(bot)),) } else { () },
        ),
      ))
    }
  }
  block(width: 100%, above: 0.5em, below: 0.5em)[
    #set par(first-line-indent: 0pt, justify: false)
    #out.join()
  ]
}

// --- Modul B: MINT, Technik & Biologie (ergänzend zu fachsatz.wasm aus Spec 035) ---
#let _sm_theorem_box(label_de, titel, stil, body, qed: false) = {
  let is_qed = qed
  let header = if is_qed {
    strong(if titel != none { titel } else { label_de })
  } else {
    _sm_theorem_counter.step()
    context {
      let n = _sm_theorem_counter.get().at(0)
      let head_txt = if titel != none and str(titel) != "" {
        [#label_de #n (#titel)]
      } else {
        [#label_de #n]
      }
      strong(head_txt)
    }
  }
  let inner = [
    #set par(first-line-indent: 0pt)
    #header. #body
    #if is_qed [#h(1fr)□]
  ]
  if stil == "rahmen" {
    block(
      width: 100%,
      above: 0.7em,
      below: 0.7em,
      inset: (x: 0.85em, y: 0.65em),
      stroke: 0.6pt + luma(120),
      radius: 2pt,
      breakable: true,
      inner,
    )
  } else if stil == "typografisch" {
    block(width: 100%, above: 0.7em, below: 0.7em, breakable: true, inner)
  } else {
    block(
      width: 100%,
      above: 0.7em,
      below: 0.7em,
      inset: (left: 0.85em, y: 0.35em),
      stroke: (left: 2pt + luma(75)),
      breakable: true,
      inner,
    )
  }
}

#let satz(titel: none, stil: "leiste", body) = _sm_theorem_box("Satz", titel, stil, body)
#let definition(titel: none, stil: "leiste", body) = _sm_theorem_box("Definition", titel, stil, body)
#let beispiel(titel: none, stil: "leiste", body) = _sm_theorem_box("Beispiel", titel, stil, body)
#let beweis(titel: "Beweis", body) = _sm_theorem_box("Beweis", titel, "typografisch", body, qed: true)

#let variablen(..paare) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let items = paare.pos()
  let rows = items.filter(p => type(p) == array and p.len() >= 2).map(p => [*#p.at(0):* #p.at(1)])
  if rows.len() == 0 {
    none
  } else if is_html {
    text(size: 0.82em, fill: luma(80))[ (#rows.join("; "))]
  } else if _mc_enabled {
    _sm_place_margin(rows.join(linebreak()))
  } else {
    block(width: 100%, above: 0.25em, below: 0.4em)[
      #set text(size: 0.84em, fill: luma(65))
      #set par(first-line-indent: 0pt)
      #rows.join([ · ])
    ]
  }
}

#let art(name, autor: none) = {
  emph(name)
  if autor != none and str(autor).trim() != "" {
    [ #text(style: "normal", autor)]
  }
}

#let schluessel(..zeilen) = {
  block(width: 100%, above: 0.5em, below: 0.5em)[
    #set par(first-line-indent: 0pt, justify: false)
    #for z in zeilen.pos() {
      if type(z) == array and z.len() >= 2 {
        [#z.at(0) #box(width: 1fr, repeat[.]) #z.at(1)#linebreak()]
      } else {
        [#z#linebreak()]
      }
    }
  ]
}

// --- Modul C: Kunstgeschichte & Archäologie ---
#let _sm_image_with_markers(pfad, width: auto, height: auto, marker: ()) = {
  let base_img = if width != auto and height != auto {
    image(pfad, width: width, height: height)
  } else if width != auto {
    image(pfad, width: width)
  } else if height != auto {
    image(pfad, height: height)
  } else {
    image(pfad)
  }
  if marker.len() == 0 {
    base_img
  } else {
    box[
      #base_img
      #for m in marker {
        if type(m) == array and m.len() >= 3 {
          let mx = m.at(0)
          let my = m.at(1)
          let mlbl = str(m.at(2))
          place(
            top + left,
            dx: mx - 2.6mm,
            dy: my - 2.6mm,
            circle(
              radius: 2.6mm,
              fill: rgb(255, 255, 255, 225),
              stroke: 0.9pt + rgb("#9e1b1b"),
              align(center + horizon, text(size: 6.5pt, weight: "bold", fill: rgb("#9e1b1b"), mlbl)),
            ),
          )
        }
      }
    ]
  }
}

#let _sm_emit_bildnachweis(kind_label, titel_txt, nachweis) = {
  if nachweis != none and str(nachweis).trim() != "" {
    context {
      let c = if kind_label == "Taf." {
        numbering("I", ..counter(figure.where(kind: "tafel")).get())
      } else {
        numbering("1", ..counter(figure.where(kind: image)).get())
      }
      [#metadata((prefix: kind_label, num: c, titel: str(titel_txt), nachweis: str(nachweis))) <sm-bildnachweis>]
    }
  }
}

#let werk(
  pfad,
  kuenstler: none,
  titel: none,
  jahr: none,
  technik: none,
  masse: none,
  ort: none,
  nachweis: none,
  breite: 85%,
  marker: (),
  tafel: false,
) = {
  let parts = ()
  if kuenstler != none and str(kuenstler) != "" { parts.push([#kuenstler]) }
  if titel != none and str(titel) != "" { parts.push(emph(str(titel))) }
  if jahr != none and str(jahr) != "" { parts.push([#jahr]) }
  let tail = ()
  if technik != none and str(technik) != "" { tail.push(str(technik)) }
  if masse != none and str(masse) != "" { tail.push(str(masse)) }
  if ort != none and str(ort) != "" { tail.push(str(ort)) }
  let cap = {
    parts.join(", ")
    if tail.len() > 0 {
      if parts.len() > 0 { [, ] }
      tail.join(", ")
    }
  }
  let fig_kind = if tafel { "tafel" } else { image }
  let fig_supp = if tafel { "Taf." } else { "Abb." }
  let fig_num = if tafel { "I" } else { "1" }
  figure(
    [
      #_sm_image_with_markers(pfad, width: breite, marker: marker)
      #_sm_emit_bildnachweis(fig_supp, if titel != none { titel } else { "" }, nachweis)
    ],
    kind: fig_kind,
    supplement: fig_supp,
    numbering: fig_num,
    caption: cap,
  )
}

#let fund(
  pfad,
  objekt: none,
  fundort: none,
  datierung: none,
  material: none,
  masse: none,
  inv: none,
  nachweis: none,
  breite: 85%,
  marker: (),
  tafel: false,
) = {
  let parts = ()
  if objekt != none and str(objekt) != "" { parts.push(strong(str(objekt))) }
  if fundort != none and str(fundort) != "" { parts.push(str(fundort)) }
  if datierung != none and str(datierung) != "" { parts.push(str(datierung)) }
  if material != none and str(material) != "" { parts.push(str(material)) }
  if masse != none and str(masse) != "" { parts.push(str(masse)) }
  if inv != none and str(inv) != "" { parts.push([Inv.-Nr. #inv]) }
  let fig_kind = if tafel { "tafel" } else { image }
  let fig_supp = if tafel { "Taf." } else { "Abb." }
  let fig_num = if tafel { "I" } else { "1" }
  figure(
    [
      #_sm_image_with_markers(pfad, width: breite, marker: marker)
      #_sm_emit_bildnachweis(fig_supp, if objekt != none { objekt } else { "" }, nachweis)
    ],
    kind: fig_kind,
    supplement: fig_supp,
    numbering: fig_num,
    caption: parts.join(", "),
  )
}

#let tafel(pfad, text: none, breite: 85%, nachweis: none, marker: ()) = figure(
  [
    #_sm_image_with_markers(pfad, width: breite, marker: marker)
    #_sm_emit_bildnachweis("Taf.", if text != none { _sm_content_to_plain(text) } else { "" }, nachweis)
  ],
  kind: "tafel",
  supplement: "Taf.",
  numbering: "I",
  caption: text,
)

#let verweis-rand(ziel) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html {
    [ (→ #ref(ziel))]
  } else if _mc_enabled {
    _sm_place_margin(text(size: 7.4pt, fill: luma(70))[→ #ref(ziel)])
  } else {
    [ (→ #ref(ziel))]
  }
}

#let vergleich(
  pfad1,
  pfad2,
  text1: none,
  text2: none,
  hoehe: 55mm,
  abstand: 4mm,
  unterschrift: none,
) = figure(
  grid(
    columns: (auto, auto),
    column-gutter: abstand,
    align: (center + bottom, center + bottom),
    [
      #image(pfad1, height: hoehe)
      #if text1 != none [#v(0.2em)#text(size: 0.8em, style: "italic", text1)]
    ],
    [
      #image(pfad2, height: hoehe)
      #if text2 != none [#v(0.2em)#text(size: 0.8em, style: "italic", text2)]
    ],
  ),
  caption: unterschrift,
)

#let unsicher(ch) = box(
  baseline: 0.16em,
  stack(
    dir: ttb,
    spacing: 0.08em,
    align(center, ch),
    align(center, circle(radius: 0.06em, fill: black, stroke: none)),
  ),
)

#let _sm_render_bildnachweis(blk) = {
  let btitle = blk.at("title", default: "Bildnachweis")
  [#heading(level: 1, numbering: none, if btitle != "" { btitle } else { "Bildnachweis" })]
  set par(first-line-indent: 0pt, justify: false)
  context {
    let items = query(<sm-bildnachweis>)
    if items.len() == 0 {
      text(size: 0.9em, fill: luma(115), style: "italic")[Keine Bildnachweise erfasst.]
    } else {
      for m in items {
        let v = m.value
        let label_s = v.at("prefix", default: "Abb.") + " " + v.at("num", default: "")
        let t_s = v.at("titel", default: "")
        let n_s = v.at("nachweis", default: "")
        block(above: 0.15em, below: 0.35em)[
          *#label_s:*#if t_s != "" [ #emph(t_s) —] #n_s
        ]
      }
    }
  }
}

// --- Modul D: Musikwissenschaft (Fließtext-Helfer) ---
#let _sm_svg_flat = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 10 18'><path d='M2.2 1v15.2c2.8-1.4 5.5-3.4 5.5-5.6 0-1.9-1.6-2.9-3.4-2.1L2.2 9.4' fill='none' stroke='currentColor' stroke-width='1.35' stroke-linecap='round' stroke-linejoin='round'/></svg>"
#let _sm_svg_sharp = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 18'><path d='M4 1v16M8 0.5v16M1.2 6.8l9.6-2.4M1.2 12.8l9.6-2.4' fill='none' stroke='currentColor' stroke-width='1.3' stroke-linecap='round'/></svg>"
#let _sm_svg_natural = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 10 18'><path d='M2.4 1v10.2l5.2-1.3M7.6 17V6.8L2.4 8.1' fill='none' stroke='currentColor' stroke-width='1.35' stroke-linecap='round' stroke-linejoin='round'/></svg>"

#let b = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html { "♭" } else { box(baseline: 18%, image(bytes(_sm_svg_flat.replace("currentColor", "#1f1b16")), height: 0.98em)) }
}
#let kreuz = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html { "♯" } else { box(baseline: 18%, image(bytes(_sm_svg_sharp.replace("currentColor", "#1f1b16")), height: 0.96em)) }
}
#let aufloesung = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html { "♮" } else { box(baseline: 18%, image(bytes(_sm_svg_natural.replace("currentColor", "#1f1b16")), height: 0.96em)) }
}

#let gb(..ziffern) = box(
  baseline: 22%,
  stack(
    dir: ttb,
    spacing: 0.12em,
    ..ziffern.pos().map(z => align(center, text(size: 0.66em, str(z)))),
  ),
)

#let akkord(name, body) = box(
  baseline: 0pt,
  stack(
    dir: ttb,
    spacing: 0.12em,
    align(left, text(size: 0.68em, weight: "bold", fill: luma(55), str(name))),
    body,
  ),
)

// Lektorats-Markierungen (Spec 011): Reinschrift vs. Korrekturfahne
#let _prio_color(prio) = if prio == "hoch" {
  rgb("#b91c1c")
} else if prio == "info" {
  rgb("#1d4ed8")
} else {
  rgb("#b45309")
}

#let _prio_bg(prio) = if prio == "hoch" {
  rgb("#fee2e2")
} else if prio == "info" {
  rgb("#dbeafe")
} else {
  rgb("#fef3c7")
}

#let ins(prio: "mittel", notiz: none, erledigt: false, autor: none, body) = {
  if proof_mode == "proof" {
    if erledigt {
      body
    } else {
      box(
        fill: rgb("#dcfce7"),
        inset: (x: 1.5pt, y: 0.5pt),
        radius: 1.5pt,
        underline(stroke: 0.8pt + rgb("#15803d"), text(fill: rgb("#166534"), body)),
      )
      if notiz != none and notiz != "" {
        super(text(size: 0.65em, fill: _prio_color(prio), [ (#notiz)]))
      }
    }
  } else {
    body
  }
}

#let del(prio: "mittel", notiz: none, erledigt: false, autor: none, body) = {
  if proof_mode == "proof" {
    if not erledigt {
      box(
        fill: rgb("#fee2e2"),
        inset: (x: 1.5pt, y: 0.5pt),
        radius: 1.5pt,
        strike(stroke: 0.8pt + rgb("#b91c1c"), text(fill: rgb("#991b1b"), body)),
      )
      if notiz != none and notiz != "" {
        super(text(size: 0.65em, fill: _prio_color(prio), [ (#notiz)]))
      }
    }
  } else {
    none
  }
}

#let sub(prio: "mittel", notiz: none, erledigt: false, autor: none, alt, neu) = {
  if proof_mode == "proof" {
    if erledigt {
      neu
    } else {
      del(prio: prio, erledigt: false, alt)
      h(0.15em)
      ins(prio: prio, notiz: notiz, erledigt: false, neu)
    }
  } else {
    neu
  }
}

#let mark(prio: "mittel", notiz: none, erledigt: false, autor: none, body) = {
  if proof_mode == "proof" {
    if erledigt {
      body
    } else {
      highlight(fill: _prio_bg(prio), body)
      if notiz != none and notiz != "" {
        super(text(size: 0.65em, fill: _prio_color(prio), [ (#notiz)]))
      }
    }
  } else {
    body
  }
}

#let notiz(prio: "mittel", erledigt: false, autor: none, body) = {
  if proof_mode == "proof" {
    let fg = _prio_color(prio)
    let bg = _prio_bg(prio)
    block(
      width: 100%,
      above: 0.5em,
      below: 0.5em,
      inset: (x: 0.65em, y: 0.45em),
      radius: 2pt,
      fill: if erledigt { luma(245) } else { bg },
      stroke: (left: 2.5pt + if erledigt { luma(160) } else { fg }, rest: 0.4pt + if erledigt { luma(200) } else { fg }),
      {
        set par(first-line-indent: 0pt, justify: false)
        set text(size: 0.85em, fill: if erledigt { luma(120) } else { luma(30) })
        let prefix = if autor != none and autor != "" { [Notiz (#autor): ] } else { [Notiz: ] }
        if erledigt {
          strike([*#prefix*#body])
        } else {
          [*#text(fill: fg, prefix)*#body]
        }
      },
    )
  } else {
    none
  }
}

#let lang(code, body) = {
  let parts = code.replace("_", "-").split("-")
  let base = parts.at(0, default: "de")
  let reg = if parts.len() > 1 { upper(parts.at(1)) } else { none }
  set text(lang: base, region: reg)
  set smartquote(enabled: true, quotes: _smartquote_for(none, code))
  body
}

// Abschnitte ohne Einzug & gestufte Einrückung (Spec 013)
#let ohne-einzug(body) = {
  block(width: 100%, above: 0.5em, below: 0.5em)[
    #set par(first-line-indent: 0pt)
    #body
  ]
}

#let einzug(stufe: 1, body) = {
  let clamped = calc.max(1, calc.min(6, int(stufe)))
  pad(left: clamped * 1.5em)[
    #set par(first-line-indent: 0pt)
    #body
  ]
}

// Deutsche Sortiernormalisierung (DIN 5007-1: ä->a, ö->o, ü->u, ß->ss)
#let _sm_de_sort_key(s) = {
  let out = lower(str(s)).trim()
  out = out.replace("ä", "a").replace("ö", "o").replace("ü", "u").replace("ß", "ss")
  out = out.replace("é", "e").replace("è", "e").replace("á", "a").replace("à", "a")
  out
}

#let gl(id, ..body) = if body.pos().len() > 0 { body.pos().at(0) } else { [#id] }

// MINT- & Fachsatz-Fallbacks (Spec 035; verfeinert durch fachsatz.wasm im Staging)
#let chem(formula) = text(style: "normal", str(formula))
#let si(expr) = text(style: "normal", str(expr))
#let sparkline(data, ..args) = {
  let named = args.named()
  let svg = named.at("svg", default: none)
  let w = named.at("breite", default: 28mm)
  if svg != none and str(svg) != "" {
    box(baseline: 18%, image(svg, width: w))
  } else {
    text(size: 0.78em, fill: luma(110), style: "italic")[\[Sparkline\]]
  }
}
#let massstab(laenge: 5, einheit: "cm", ..args) = {
  let named = args.named()
  let svg = named.at("svg", default: none)
  let w = named.at("breite", default: 55mm)
  let cap = named.at("beschriftung", default: none)
  align(center)[
    #block(above: 0.3em, below: 0.5em, breakable: false)[
      #if svg != none and str(svg) != "" {
        image(svg, width: w)
      } else {
        text(size: 0.85em, fill: luma(100))[\[Maßstab #laenge #einheit\]]
      }
      #if cap != none and str(cap) != "" {
        linebreak()
        text(size: 0.82em, fill: luma(70), cap)
      }
    ]
  ]
}
#let inschrift(body) = block(
  width: 100%,
  inset: (left: 1.2em, y: 0.35em),
  stroke: (left: 1.2pt + luma(150)),
  breakable: false,
)[
  #set par(first-line-indent: 0pt, justify: false)
  #body
]

#let _sm_render_glossar(blk) = {
  let gtitle = blk.at("title", default: "Glossar")
  let entries = blk.at("glossary_entries", default: ())
  [#heading(level: 1, numbering: none, if gtitle != "" { gtitle } else { "Glossar" })]
  set par(first-line-indent: 0pt, justify: false)
  if entries.len() == 0 {
    text(size: 0.9em, fill: luma(115), style: "italic")[Keine Glossar-Einträge.]
  } else {
    let last_letter = ""
    for e in entries {
      let term = str(e.at("begriff", default: ""))
      let pron = str(e.at("aussprache", default: ""))
      let kurz = str(e.at("kurz", default: ""))
      let lang = str(e.at("lang", default: ""))
      let desc = if lang != "" { lang } else { kurz }
      let refs = e.at("siehe_auch", default: ())
      let first_ch = if term.len() > 0 { upper(term.clusters().at(0)) } else { "" }
      if first_ch != "" and first_ch != last_letter {
        v(0.55em)
        text(size: 1.05em, weight: "bold", fill: luma(60), first_ch)
        v(0.15em)
        last_letter = first_ch
      }
      block(width: 100%, above: 0.15em, below: 0.55em, breakable: false)[
        *#term*#if pron != "" [ \[#pron\]]
        #if desc != "" [ — #desc]
        #if refs.len() > 0 [ #text(size: 0.85em, fill: luma(90), style: "italic")[ (siehe auch: #refs.join(", "))]]
      ]
    }
  }
}

#let _sm_render_abkuerzungen(blk) = {
  let atitle = blk.at("title", default: "Abkürzungsverzeichnis")
  let entries = blk.at("glossary_entries", default: ())
  [#heading(level: 1, numbering: none, if atitle != "" { atitle } else { "Abkürzungsverzeichnis" })]
  set par(first-line-indent: 0pt, justify: false)
  if entries.len() == 0 {
    text(size: 0.9em, fill: luma(115), style: "italic")[Keine Abkürzungen.]
  } else {
    grid(
      columns: (auto, 1fr),
      column-gutter: 1.4em,
      row-gutter: 0.45em,
      align: (left + top, left + top),
      ..entries.map(e => {
        let term = str(e.at("begriff", default: ""))
        let kurz = str(e.at("kurz", default: ""))
        let lang = str(e.at("lang", default: ""))
        let desc = if kurz != "" { kurz } else { lang }
        ([*#term*], [#desc])
      }).flatten()
    )
  }
}

// Register-Makro (Spec 013): #reg("Dessau", art: "orte"), #reg("Dessau", unter: "Schloss", art: "orte"), #reg[Dessau]
#let reg(begriff, unter: none, art: "stichwort", anzeigen: auto, ..rest) = {
  let key = _sm_content_to_plain(begriff).trim()
  let show_inline = rest.pos().len() > 0 or type(begriff) == content or anzeigen == true
  [#metadata((begriff: key, unter: unter, art: art)) <sm-register>]
  if rest.pos().len() > 0 {
    rest.pos().at(0)
  } else if show_inline {
    begriff
  }
}

#let _sm_format_pages(pages) = {
  let uniq = ()
  for p in pages.sorted() {
    if uniq.len() == 0 or uniq.last() != p {
      uniq.push(p)
    }
  }
  if uniq.len() == 0 {
    ""
  } else {
    let ranges = ()
    let start = uniq.at(0)
    let end = uniq.at(0)
    for p in uniq.slice(1) {
      if p == end + 1 {
        end = p
      } else {
        ranges.push(if start == end { str(start) } else { str(start) + "–" + str(end) })
        start = p
        end = p
      }
    }
    ranges.push(if start == end { str(start) } else { str(start) + "–" + str(end) })
    ranges.join(", ")
  }
}

#let _sm_render_register(reg_id, reg_title) = {
  let title_txt = if reg_title != "" { reg_title } else { "Register" }
  [#heading(level: 1, numbering: none, title_txt)]
  context {
    let raw = query(<sm-register>).filter(m => {
      let val = m.value
      if reg_id == "" { true } else { val.at("art", default: "stichwort") == reg_id }
    })
    if raw.len() == 0 {
      text(size: 0.9em, fill: luma(110), style: "italic")[Keine Einträge.]
    } else {
      let main_pages = (:)
      let main_labels = (:)
      let sub_map = (:)
      for item in raw {
        let val = item.value
        let term = str(val.at("begriff", default: "")).trim()
        if term == "" { continue }
        let sort_k = _sm_de_sort_key(term)
        let pg = counter(page).at(item.location()).first()
        let unter = val.at("unter", default: none)
        if not (sort_k in main_labels) {
          main_labels.insert(sort_k, term)
          main_pages.insert(sort_k, ())
          sub_map.insert(sort_k, (:))
        }
        if unter == none or str(unter).trim() == "" {
          main_pages.at(sort_k).push(pg)
        } else {
          let uk = _sm_de_sort_key(str(unter))
          let sm = sub_map.at(sort_k)
          if not (uk in sm) {
            sm.insert(uk, (label: str(unter).trim(), pages: ()))
          }
          sm.at(uk).pages.push(pg)
          sub_map.insert(sort_k, sm)
        }
      }

      let keys = main_labels.keys().sorted()
      set par(first-line-indent: 0pt, justify: false, leading: 0.45em)
      set text(size: 0.88em)
      columns(2, gutter: 1.4em)[
        #let prev_letter = ""
        #for k in keys {
          let first_ch = if k.len() > 0 { upper(k.slice(0, 1)) } else { "" }
          if first_ch != prev_letter {
            if prev_letter != "" { v(0.6em) }
            text(weight: "bold", size: 1.05em, first_ch)
            v(0.25em)
            prev_letter = first_ch
          }
          let label_txt = main_labels.at(k)
          let p_str = _sm_format_pages(main_pages.at(k))
          block(above: 0pt, below: 0.2em)[
            #label_txt#if p_str != "" [ #p_str]
          ]
          let sm = sub_map.at(k)
          for uk in sm.keys().sorted() {
            let entry = sm.at(uk)
            let sp = _sm_format_pages(entry.pages)
            block(above: 0pt, below: 0.18em, inset: (left: 1.1em))[
              #entry.label#if sp != "" [ #sp]
            ]
          }
        }
      ]
    }
  }
}

// Kapitelweises CSL-Literaturverzeichnis (vorformatiert via hayagriva in sm-core)
#let _sm_chapter_bib(title: [Literatur], hanging: true, entries: ()) = {
  if entries.len() > 0 {
    block(width: 100%, above: 1.4em, below: 0.8em, breakable: true)[
      #heading(level: 2, numbering: none, outlined: false, title)
      #set text(size: 0.88em)
      #set par(
        justify: true,
        leading: 0.5em,
        first-line-indent: 0pt,
        hanging-indent: if hanging { 1.4em } else { 0pt },
      )
      #for e in entries {
        block(above: 0pt, below: 0.35em, e)
      }
    ]
  }
}

#let _sm_format_authors_inline(authors) = {
  authors.map(a => {
    let n = str(a.at("name", default: "")).trim()
    let o = str(a.at("ort", default: "")).trim()
    if o != "" { n + " (" + o + ")" } else { n }
  }).join(", ")
}

#let _sm_format_authors_short(authors) = {
  authors.map(a => str(a.at("name", default: "")).trim()).filter(s => s != "").join(" / ")
}

// Spec 014: Unsichtbare TaxoLang-Anker & gestylte Infobox im Manuskript
#let anker(id) = none

#let infobox(
  titel: none,
  variante: "hinweis",
  stil: none,
  farbe: none,
  hintergrund: none,
  radius: none,
  sw: none,
  icon: true,
  body,
) = {
  let eff_sw = if sw != none { sw } else { false }
  let eff_stil = if stil != none and stil != "" { stil } else { "linie" }
  let eff_radius = if radius != none { radius } else if eff_stil == "karte" { 5pt } else { 2pt }
  let v_meta = if variante == "tipp" {
    (accent: rgb("#15803d"), bg: rgb("#f0fdf4"), glyph: "✦ ")
  } else if variante == "achtung" {
    (accent: rgb("#b91c1c"), bg: rgb("#fef2f2"), glyph: "⚠ ")
  } else if variante == "exkurs" {
    (accent: rgb("#1d4ed8"), bg: rgb("#eff6ff"), glyph: "§ ")
  } else if variante == "zitat" {
    (accent: rgb("#6b7280"), bg: luma(248), glyph: "„ ")
  } else {
    (accent: luma(110), bg: luma(246), glyph: "ℹ ")
  }
  let eff_accent = if eff_sw {
    luma(55)
  } else if farbe != none and farbe != "" {
    if type(farbe) == color { farbe } else { rgb(str(farbe)) }
  } else {
    v_meta.accent
  }
  let eff_bg = if eff_stil == "minimal" {
    none
  } else if eff_sw {
    luma(246)
  } else if hintergrund != none and hintergrund != "" {
    if type(hintergrund) == color { hintergrund } else { rgb(str(hintergrund)) }
  } else {
    v_meta.bg
  }
  let eff_stroke = if eff_stil == "rahmen" {
    0.85pt + eff_accent
  } else if eff_stil == "karte" {
    0.5pt + eff_accent.lighten(45%)
  } else if eff_stil == "minimal" {
    (left: 1.6pt + eff_accent)
  } else {
    (left: 2.5pt + eff_accent, rest: 0.4pt + luma(205))
  }
  let eff_glyph = if icon { v_meta.glyph } else { "" }

  block(
    width: 100%,
    above: 0.9em,
    below: 0.9em,
    inset: (x: 0.95em, y: 0.7em),
    fill: eff_bg,
    stroke: eff_stroke,
    radius: eff_radius,
    breakable: true,
  )[
    #set par(first-line-indent: 0pt)
    #set text(size: 0.92em)
    #if titel != none and titel != "" [
      #text(weight: "bold", fill: if eff_sw { luma(25) } else { eff_accent.darken(15%) })[#eff_glyph#titel]
      #v(0.25em)
    ]
    #body
  ]
}

// Spec 014: Universeller Baustein `taxo_verzeichnis` (glossar | autoren | karten | bestimmung | liste)
#let _sm_render_taxo_verzeichnis(blk) = {
  let vtitle = blk.at("title", default: "Verzeichnis")
  let layout = blk.at("layout", default: "liste")
  let show_portrait = blk.at("show_portrait", default: false)
  let entries = blk.at("taxo_entries", default: ())

  [#heading(level: 1, numbering: none, if vtitle != "" { vtitle } else { "Verzeichnis" })]
  set par(first-line-indent: 0pt, justify: false)

  if entries.len() == 0 {
    text(size: 0.9em, fill: luma(115), style: "italic")[Keine passenden Einträge gefunden.]
  } else {
    for e in entries {
      let etitle = str(e.at("title", default: ""))
      let ecat = str(e.at("category", default: ""))
      let edate = str(e.at("date", default: ""))
      let edepth = int(e.at("depth", default: 0))
      let esyns = e.at("synonyms", default: ())
      let efields = e.at("fields", default: ())
      let ebody = str(e.at("body", default: ""))
      let eportrait = e.at("portrait", default: none)
      let has_img = show_portrait and eportrait != none and eportrait != ""

      let field_line = if efields.len() > 0 {
        efields.map(pair => [*#pair.at(0):* #pair.at(1)]).join([ · ])
      } else {
        none
      }

      if layout == "glossar" {
        block(width: 100%, above: 0.25em, below: 0.65em, breakable: false)[
          *#etitle*#if esyns.len() > 0 [ #emph[(#esyns.join(", "))]]#if edate != "" [ (#edate)]
          #if ebody != "" [ — #ebody]
          #if field_line != none [\ #text(size: 0.85em, fill: luma(80), field_line)]
        ]
      } else if layout == "autoren" {
        block(width: 100%, above: 0.4em, below: 0.95em, breakable: false)[
          #let content_col = [
            *#text(size: 1.04em, etitle)*#if edate != "" [ #text(size: 0.88em, fill: luma(90), [(#edate)])]
            #if field_line != none [\ #text(size: 0.86em, fill: luma(75), field_line)]
            #if ebody != "" [\ #text(size: 0.92em, ebody)]
          ]
          #if has_img {
            grid(
              columns: (24mm, 1fr),
              column-gutter: 4mm,
              align: (top + left, top + left),
              image(eportrait, width: 24mm),
              content_col,
            )
          } else {
            content_col
          }
        ]
      } else if layout == "karten" {
        block(
          width: 100%,
          above: 0.45em,
          below: 0.85em,
          inset: (x: 0.9em, y: 0.65em),
          fill: luma(248),
          stroke: 0.5pt + luma(200),
          radius: 3pt,
          breakable: false,
        )[
          #let body_col = [
            #text(size: 1.05em, weight: "bold", etitle)
            #if ecat != "" [ #h(0.4em) #text(size: 0.78em, fill: luma(95), upper(ecat))]
            #if esyns.len() > 0 [\ #text(size: 0.86em, style: "italic", fill: luma(80), esyns.join(", "))]
            #if efields.len() > 0 [
              #v(0.25em)
              #text(size: 0.86em, field_line)
            ]
            #if ebody != "" [
              #v(0.25em)
              #text(size: 0.92em, ebody)
            ]
          ]
          #if has_img {
            grid(
              columns: (28mm, 1fr),
              column-gutter: 4.5mm,
              align: (top + left, top + left),
              image(eportrait, width: 28mm),
              body_col,
            )
          } else {
            body_col
          }
        ]
      } else if layout == "bestimmung" {
        pad(left: calc.min(5, edepth) * 1.2em)[
          #block(
            width: 100%,
            above: 0.35em,
            below: 0.75em,
            inset: (left: 0.65em),
            stroke: (left: if edepth > 0 { 1.2pt + luma(185) } else { 2pt + luma(100) }),
            breakable: false,
          )[
            #let bcol = [
              *#etitle*#if ecat != "" [ #text(size: 0.8em, fill: luma(95), [(#ecat)])]
              #if esyns.len() > 0 [\ #text(size: 0.85em, style: "italic", fill: luma(80), esyns.join(", "))]
              #if field_line != none [\ #text(size: 0.85em, field_line)]
              #if ebody != "" [\ #text(size: 0.9em, ebody)]
            ]
            #if has_img {
              grid(
                columns: (22mm, 1fr),
                column-gutter: 4mm,
                align: (top + left, top + left),
                image(eportrait, width: 22mm),
                bcol,
              )
            } else {
              bcol
            }
          ]
        ]
      } else {
        block(width: 100%, above: 0.2em, below: 0.5em, breakable: false)[
          *#etitle*#if ecat != "" [ (#ecat)]#if edate != "" [ · #edate]
          #if ebody != "" [\ #text(size: 0.9em, ebody)]
        ]
      }
    }
  }
}

// --- 9b. Cooklang-Rezepte & Zutaten-Register (Spec 019) ---
// Typografie inspiriert von typst/examples/neapolitan-pizza.typ (cooklang-rs, MIT License)
#let _sm_ing_accent = rgb(181, 71, 8)
#let _sm_cw_accent = rgb(39, 103, 73)
#let _sm_timer_accent = rgb(11, 95, 165)

#let rezept(
  source,
  portionen: none,
  bild: none,
  titel: none,
  spalte: auto,
  layout: auto,
  akzent: auto,
  sw: auto,
  bild_pos: auto,
  zeiten: auto,
  geschirr: auto,
  tags: auto,
  hervorhebung: auto,
) = {
  let raw_str = read(source)
  let r = json(bytes(raw_str))
  let r_err = r.at("error", default: none)
  let r_title = if titel != none and titel != "" {
    titel
  } else {
    r.at("title", default: "Rezept")
  }
  let eff_sw = _sm_as_bool(sw, _recipe_sw)
  let eff_akzent_raw = if akzent == auto { _recipe_akzent } else { akzent }
  let eff_ing_accent = if eff_sw {
    luma(35)
  } else {
    _sm_parse_hex_color(eff_akzent_raw, _sm_ing_accent)
  }
  let eff_cw_accent = if eff_sw { luma(65) } else { _sm_cw_accent }
  let eff_timer_accent = if eff_sw { luma(50) } else { _sm_timer_accent }
  let eff_box_fill = if eff_sw { luma(247) } else { rgb(250, 248, 244) }
  let eff_layout = if layout == auto or layout == none or layout == "" {
    if _recipe_layout != "" { _recipe_layout } else { "randspalte-links" }
  } else {
    layout
  }
  let eff_spalte = _parse_ratio_or_len(if spalte == auto { _recipe_spalte } else { spalte }, 34%)
  let eff_bild_pos = if bild_pos == auto or bild_pos == none or bild_pos == "" {
    _recipe_bild_pos
  } else {
    bild_pos
  }
  let eff_zeiten = _sm_as_bool(zeiten, _recipe_zeiten)
  let eff_geschirr = _sm_as_bool(geschirr, _recipe_geschirr)
  let eff_tags = _sm_as_bool(tags, _recipe_tags)
  let eff_hl = _sm_as_bool(hervorhebung, _recipe_hervorhebung)

  if r_err != none {
    block(
      width: 100%,
      above: 0.8em,
      below: 1.0em,
      inset: 8pt,
      radius: 4pt,
      fill: rgb(254, 242, 242),
      stroke: 0.6pt + rgb(220, 38, 38),
      breakable: false,
    )[
      #text(weight: "bold", fill: rgb(153, 27, 27))[Rezept-Hinweis: #r_title]
      #linebreak()
      #text(size: 0.9em, fill: rgb(127, 29, 29))[#r_err]
    ]
  } else {
    let r_servings = if portionen != none { portionen } else { r.at("servings", default: none) }
    let r_prep = r.at("prep_time", default: "")
    let r_cook = r.at("cook_time", default: "")
    let r_total = r.at("total_time", default: "")
    let r_course = r.at("course", default: "")
    let r_author = r.at("author", default: "")
    let r_desc = r.at("description", default: "")
    let r_tags = r.at("tags", default: ())
    let r_ings = r.at("ingredients", default: ())
    let r_cws = r.at("cookware", default: ())
    let r_secs = r.at("sections", default: ())

    // Metadaten-Marker für das automatische Zutaten-Register einsammeln
    for ing in r_ings {
      let zname = ing.at("display_name", default: ing.at("name", default: "")).trim()
      if zname != "" {
        [#metadata((zutat: zname, rezept: r_title)) <sm-zutat>]
      }
    }

    let bild_block = if bild != none and bild != "" and eff_bild_pos != "aus" {
      let resolved_bild = if bild.starts-with("/") { bild } else { "/" + bild }
      box(clip: true, radius: 4pt, width: 100%, image(resolved_bild, width: 100%))
    } else {
      none
    }

    let ing_box = block(
      width: 100%,
      inset: (x: 8pt, y: if eff_layout == "kompakt" { 5pt } else { 7pt }),
      radius: 4pt,
      fill: eff_box_fill,
      stroke: (left: 1.8pt + eff_ing_accent),
      breakable: true,
    )[
      #text(weight: "bold", size: 0.9em, tracking: 0.04em, upper("Zutaten"))
      #v(0.4em)
      #set text(size: if eff_layout == "kompakt" { 0.84em } else { 0.88em }, number-type: "lining", number-width: "tabular")
      #set par(leading: 0.52em, spacing: if eff_layout == "kompakt" { 0.3em } else { 0.42em })
      #if r_ings.len() == 0 [
        #text(fill: luma(120), style: "italic")[Keine Zutaten angegeben.]
      ] else {
        for ing in r_ings [
          #let qty = ing.at("quantity", default: "")
          #let nm = ing.at("display_name", default: ing.at("name", default: ""))
          #let nt = ing.at("note", default: "")
          #let opt = ing.at("optional", default: false)
          #if qty != "" [#text(weight: "bold", qty) ]#nm#if opt [ #text(size: 0.85em, fill: luma(110))[(opt.)]]#if nt != "" [ #text(size: 0.85em, style: "italic", fill: luma(95))[, #nt]] \
        ]
      }
      #if eff_geschirr and r_cws.len() > 0 [
        #v(0.8em)
        #line(length: 100%, stroke: 0.4pt + luma(215))
        #v(0.5em)
        #text(weight: "bold", size: 0.82em, tracking: 0.04em, upper("Kochgeschirr"))
        #v(0.3em)
        #for cw in r_cws [
          #let cqty = cw.at("quantity", default: "")
          #if cqty != "" [#text(weight: "bold", cqty) ]#text(fill: eff_cw_accent, cw.at("name", default: "")) \
        ]
      ]
    ]

    let steps_box = [
      #set par(first-line-indent: 0pt, justify: false, leading: if eff_layout == "kompakt" { 0.48em } else { 0.58em }, spacing: if eff_layout == "kompakt" { 0.45em } else { 0.65em })
      #for sec in r_secs {
        let sname = sec.at("name", default: none)
        if sname != none and sname != "" [
          #v(0.25em)
          #text(weight: "bold", size: 0.94em, fill: luma(40), sname)
          #v(0.2em)
        ]
        for entry in sec.at("content", default: ()) {
          let et = entry.at("type", default: "")
          if et == "step" {
            let snum = entry.at("number", default: 1)
            let runs = entry.at("runs", default: ())
            grid(
              columns: (1.5em, 1fr),
              column-gutter: 0.3em,
              align: (top + right, top + left),
              text(weight: "bold", fill: eff_ing_accent)[#snum.],
              [
                #for run in runs {
                  let rk = run.at("kind", default: "text")
                  let rt = run.at("text", default: "")
                  if eff_hl {
                    if rk == "ingredient" {
                      text(weight: "bold", fill: eff_ing_accent, rt)
                    } else if rk == "cookware" {
                      text(weight: "bold", fill: eff_cw_accent, rt)
                    } else if rk == "timer" {
                      text(weight: "bold", fill: eff_timer_accent, rt)
                    } else if rk == "quantity" {
                      text(weight: "bold", rt)
                    } else {
                      rt
                    }
                  } else {
                    rt
                  }
                }
              ],
            )
            v(if eff_layout == "kompakt" { 0.16em } else { 0.25em })
          } else if et == "note" {
            text(style: "italic", fill: luma(75), entry.at("text", default: ""))
            v(0.35em)
          }
        }
      }
    ]

    block(width: 100%, above: 1.0em, below: 1.4em)[
      // Unbrechbarer Rezeptkopf inkl. Zeit-/Portions-Leiste & optionalem Gericht-Foto
      #block(width: 100%, breakable: false, below: 0.8em)[
        #heading(level: 2, numbering: none, outlined: true, r_title)
        #if r_desc != "" [
          #text(size: 0.92em, style: "italic", fill: luma(75), r_desc)
          #v(0.35em)
        ]
        #let meta_parts = ()
        #if r_servings != none { meta_parts.push("Portionen: " + str(r_servings)) }
        #if eff_zeiten {
          if r_prep != "" { meta_parts.push("Vorbereitung: " + r_prep) }
          if r_cook != "" { meta_parts.push("Kochzeit: " + r_cook) }
          if r_total != "" and r_total != r_prep and r_total != r_cook { meta_parts.push("Gesamt: " + r_total) }
        }
        #if r_course != "" { meta_parts.push(r_course) }
        #if r_author != "" { meta_parts.push("von " + r_author) }
        #if meta_parts.len() > 0 [
          #block(
            width: 100%,
            inset: (x: 8pt, y: 5pt),
            radius: 3pt,
            fill: luma(246),
            stroke: (top: 0.6pt + luma(205), bottom: 0.6pt + luma(205)),
          )[
            #text(size: 0.85em, fill: luma(55), meta_parts.join("  ·  "))
          ]
        ]
        #if eff_tags and r_tags.len() > 0 [
          #v(0.25em)
          #text(size: 0.78em, fill: luma(105), r_tags.map(t => "#" + t).join("  "))
        ]
        #if eff_bild_pos == "oben" and bild_block != none [
          #v(0.6em)
          #bild_block
        ]
      ]

      #if eff_layout == "klassisch" [
        #ing_box
        #v(0.75em)
        #steps_box
      ] else if eff_layout == "zweispaltig" [
        #grid(
          columns: (1fr, 1fr),
          column-gutter: 6mm,
          align: (top + left, top + left),
          ing_box,
          steps_box,
        )
      ] else if eff_layout == "randspalte-rechts" [
        #grid(
          columns: (1fr, eff_spalte),
          column-gutter: 6mm,
          align: (top + left, top + left),
          steps_box,
          ing_box,
        )
      ] else [
        #grid(
          columns: (eff_spalte, 1fr),
          column-gutter: if eff_layout == "kompakt" { 4mm } else { 6mm },
          align: (top + left, top + left),
          ing_box,
          steps_box,
        )
      ]

      #if eff_bild_pos == "unten" and bild_block != none [
        #v(0.7em)
        #bild_block
      ]
    ]
  }
}

// Bearbeitbarer Randspalten-Baustein für Prosa-Typst-Rezepte (Spec 027)
#let rezept-spalten(
  seite: auto,
  breite: auto,
  akzent: auto,
  sw: auto,
  zutaten,
  zubereitung,
) = context {
  let eff_sw = _sm_as_bool(sw, _recipe_sw)
  let eff_akzent_raw = if akzent == auto { _recipe_akzent } else { akzent }
  let eff_accent = if eff_sw {
    luma(35)
  } else {
    _sm_parse_hex_color(eff_akzent_raw, _sm_ing_accent)
  }
  let eff_box_fill = if eff_sw { luma(247) } else { rgb(250, 248, 244) }
  let eff_breite = _parse_ratio_or_len(if breite == auto { _recipe_spalte } else { breite }, 34%)
  let eff_seite = if seite == auto or seite == none or seite == "" {
    if _recipe_layout == "randspalte-rechts" {
      "rechts"
    } else if _recipe_layout == "klassisch" {
      "oben"
    } else {
      "links"
    }
  } else {
    lower(str(seite))
  }

  let ing_box = block(
    width: 100%,
    inset: (x: 8pt, y: 7pt),
    radius: 4pt,
    fill: eff_box_fill,
    stroke: (left: 1.8pt + eff_accent),
    breakable: true,
    [
      #set par(first-line-indent: 0pt, justify: false, leading: 0.52em, spacing: 0.42em)
      #zutaten
    ],
  )
  let steps_box = [
    #set par(first-line-indent: 0pt, justify: false, leading: 0.58em, spacing: 0.6em)
    #zubereitung
  ]

  let is_html = if "target" in std { target() == "html" } else { false }
  if is_html or eff_seite == "oben" {
    block(width: 100%, above: 0.6em, below: 1.0em)[
      #ing_box
      #v(0.75em)
      #steps_box
    ]
  } else if eff_seite == "rechts" {
    block(width: 100%, above: 0.6em, below: 1.0em)[
      #grid(
        columns: (1fr, eff_breite),
        column-gutter: 6mm,
        align: (top + left, top + left),
        steps_box,
        ing_box,
      )
    ]
  } else {
    block(width: 100%, above: 0.6em, below: 1.0em)[
      #grid(
        columns: (eff_breite, 1fr),
        column-gutter: 6mm,
        align: (top + left, top + left),
        ing_box,
        steps_box,
      )
    ]
  }
}

// Inline-Zutatenmarker für frei bearbeitbare Text-Rezepte -> speist <sm-zutat> (Spec 027)
#let zutat(name: auto, rezept: auto, hervorheben: false, body) = context {
  let zname = if name != auto and name != none and str(name).trim() != "" {
    str(name).trim()
  } else {
    _sm_content_to_plain(body).trim()
  }
  let rtitle = if rezept != auto and rezept != none and str(rezept).trim() != "" {
    str(rezept).trim()
  } else {
    let prev = query(selector(heading).before(here()))
    if prev.len() > 0 {
      _sm_content_to_plain(prev.last().body).trim()
    } else {
      "Rezept"
    }
  }
  if zname != "" {
    [#metadata((zutat: zname, rezept: rtitle)) <sm-zutat>]
  }
  if hervorheben and _recipe_hervorhebung {
    let eff_accent = if _recipe_sw {
      luma(35)
    } else {
      _sm_parse_hex_color(_recipe_akzent, _sm_ing_accent)
    }
    text(weight: "bold", fill: eff_accent, body)
  } else {
    body
  }
}

#let _sm_render_zutaten_register(reg_title) = {
  let title_txt = if reg_title != "" { reg_title } else { "Zutaten-Register" }
  [#heading(level: 1, numbering: none, title_txt)]
  context {
    let raw = query(<sm-zutat>)
    if raw.len() == 0 [
      #text(fill: luma(110), style: "italic")[Keine Zutaten-Einträge gefunden.]
    ] else {
      let grouped = (:)
      for m in raw {
        let val = m.value
        let zname = str(val.at("zutat", default: "")).trim()
        let rtitle = str(val.at("rezept", default: "")).trim()
        if zname != "" {
          let p = m.location().page()
          let key = _sm_de_sort_key(zname)
          let prev = grouped.at(key, default: (label: zname, entries: ()))
          prev.entries.push((rezept: rtitle, page: p))
          grouped.insert(key, prev)
        }
      }
      let keys = grouped.keys().sorted()
      columns(2, gutter: 7mm)[
        #set par(first-line-indent: 0pt, justify: false, spacing: 0.35em)
        #set text(size: 0.88em)
        #let prev_letter = ""
        #for k in keys {
          let item = grouped.at(k)
          let first_ch = upper(k.slice(0, count: 1))
          if first_ch != prev_letter {
            if prev_letter != "" { v(0.55em) }
            text(weight: "bold", size: 1.05em, first_ch)
            v(0.18em)
            prev_letter = first_ch
          }
          // Nach Rezept deduplizieren und Seitenzahlen zusammenfassen
          let by_recipe = (:)
          for e in item.entries {
            let r = if e.rezept != "" { e.rezept } else { "Rezept" }
            let pages = by_recipe.at(r, default: ())
            pages.push(e.page)
            by_recipe.insert(r, pages)
          }
          let parts = ()
          for r in by_recipe.keys().sorted() {
            parts.push(r + " " + _sm_format_pages(by_recipe.at(r)))
          }
          [*#item.label* — #parts.join("; ")]
          linebreak()
        }
      ]
    }
  }
}

// --- 9c. Der Setzkasten: Deklarative Buchschmuck-Bausteine (Spec 023) ---
#let szene = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let raw_sb = _sm_sk_elem("scene_break")
  align(center, block(above: 1.1em, below: 1.1em, {
    if raw_sb != none and str(raw_sb).starts-with("typst:") {
      let mode = lower(str(raw_sb).slice(6).trim())
      if mode == "raute" {
        text(size: 1.1em, fill: _sk_accent_col)[◆]
      } else {
        text(size: 0.95em, tracking: 0.45em, fill: _sk_primary_col, "* * *")
      }
    } else if raw_sb != none {
      image(_sm_sk_svg_bytes(raw_sb, is_html), height: 11pt)
    } else {
      text(size: 0.95em, tracking: 0.45em, fill: luma(95), "* * *")
    }
  }))
}

#let _sm_resolve_sk_col(farbe) = {
  if farbe == auto or farbe == none {
    _sk_accent_col
  } else if str(farbe) == "primär" or str(farbe) == "primary" {
    _sk_primary_col
  } else if str(farbe) == "akzent" or str(farbe) == "accent" {
    _sk_accent_col
  } else if _sk_is_bw {
    cmyk(0%, 0%, 0%, 100%)
  } else {
    _sm_parse_hex_color(str(farbe), _sk_accent_col)
  }
}

#let initiale(zeilen: 3, rahmen: auto, stil: auto, farbe: auto, seed: 42, plate: none, body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let lines = calc.max(2, calc.min(4, int(zeilen)))
  let eff_stil = if stil != auto and stil != none { lower(str(stil)) } else { _sk_initial_style }
  let frame_svg = _sm_sk_elem("dropcap_frame")
  let has_plate = not is_html and plate != none
  let use_frame = not is_html and not has_plate and rahmen != false and frame_svg != none
  let box_size = if lines == 2 { 2.05em } else if lines == 4 { 3.35em } else { 2.7em }
  let body_txt = if type(body) == str { body } else { "" }
  let is_syllable = body_txt.clusters().len() >= 2
  let base_cap = if lines == 2 { 1.75em } else if lines == 4 { 2.85em } else { 2.25em }
  let cap_size = if is_syllable { base_cap * 0.62 } else { base_cap }
  let txt_col = if eff_stil == "negativ" and has_plate { white } else { _sm_resolve_sk_col(farbe) }
  if is_html {
    text(weight: "bold", size: cap_size, fill: if _sk_is_bw { black } else { _sm_resolve_sk_col(farbe) }, body)
  } else {
    box(
      baseline: if lines == 2 { 22% } else if lines == 4 { 42% } else { 32% },
      width: if has_plate or use_frame { box_size } else { auto },
      height: if has_plate or use_frame { box_size } else { auto },
      inset: if has_plate or use_frame { 0pt } else { (right: 0.14em) },
      [
        #if has_plate [
          #place(center + horizon, image(str(plate), width: box_size, height: box_size))
        ] else if use_frame [
          #place(center + horizon, image(_sm_sk_svg_bytes(frame_svg, false), width: box_size, height: box_size))
        ]
        #align(center + horizon, text(font: eff_heading_fonts, weight: "bold", size: cap_size, fill: txt_col, body))
      ],
    )
  }
}

#let brief(siegel: auto, rahmen: true, body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let seal_svg = _sm_sk_elem("seal")
  let show_seal = not is_html and siegel != false and seal_svg != none
  block(
    width: 100%,
    inset: (x: 1.4em, y: 1.0em),
    above: 1.0em,
    below: 1.0em,
    stroke: if rahmen {
      if is_html { (left: 1.5pt + _sk_accent_col) } else { 0.45pt + luma(175) }
    } else {
      none
    },
    radius: 2pt,
    breakable: true,
    [
      #if show_seal [
        #place(top + right, dx: 0.4em, dy: -0.35em, image(_sm_sk_svg_bytes(seal_svg, false), height: 22pt))
      ]
      #set par(first-line-indent: 0pt)
      #body
    ],
  )
}

#let zierkasten(titel: none, stil: auto, seed: 42, farbe: auto, hoehe: auto, frame: none, corner: none, body) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let has_full_frame = not is_html and frame != none
  let corner_svg = if not is_html and not has_full_frame { _sm_sk_elem("corner") } else { none }
  let has_proc_corner = not is_html and not has_full_frame and corner != none
  let stroke_col = if farbe != auto and farbe != none { _sm_resolve_sk_col(farbe) } else { _sk_primary_col }
  block(
    width: 100%,
    height: if hoehe != auto { hoehe } else { auto },
    inset: (x: 1.5em, y: 1.1em),
    above: 1.1em,
    below: 1.1em,
    stroke: if has_full_frame or has_proc_corner or corner_svg != none { none } else { 0.6pt + stroke_col },
    breakable: false,
    [
      #if has_full_frame [
        #place(top + left, dx: -1.5em, dy: -1.1em, image(str(frame), width: 100% + 3em, height: 100% + 2.2em))
      ] else if has_proc_corner [
        #place(top + left, dx: -1.1em, dy: -0.75em, image(str(corner), height: 16pt))
        #place(top + right, dx: 1.1em, dy: -0.75em, scale(x: -100%, origin: center, image(str(corner), height: 16pt)))
        #place(bottom + left, dx: -1.1em, dy: 0.75em, scale(y: -100%, origin: center, image(str(corner), height: 16pt)))
        #place(bottom + right, dx: 1.1em, dy: 0.75em, scale(x: -100%, y: -100%, origin: center, image(str(corner), height: 16pt)))
      ] else if corner_svg != none [
        #place(top + left, dx: -1.1em, dy: -0.75em, image(_sm_sk_svg_bytes(corner_svg, false), height: 14pt))
        #place(top + right, dx: 1.1em, dy: -0.75em, scale(x: -100%, origin: center, image(_sm_sk_svg_bytes(corner_svg, false), height: 14pt)))
        #place(bottom + left, dx: -1.1em, dy: 0.75em, scale(y: -100%, origin: center, image(_sm_sk_svg_bytes(corner_svg, false), height: 14pt)))
        #place(bottom + right, dx: 1.1em, dy: 0.75em, scale(x: -100%, y: -100%, origin: center, image(_sm_sk_svg_bytes(corner_svg, false), height: 14pt)))
      ]
      #if titel != none and str(titel).trim() != "" [
        #align(center, text(font: eff_heading_fonts, weight: "bold", size: 0.92em, fill: _sk_accent_col, titel))
        #v(0.4em)
      ]
      #set par(first-line-indent: 0pt)
      #body
    ],
  )
}
#let zierrahmen = zierkasten

#let vignette(name, hoehe: 1.05em, breite: auto, farbe: auto) = context {
  let is_html = if "target" in std { target() == "html" } else { false }
  let key = lower(str(name).trim())
  let svg = if _sk_res != none {
    let vmap = _sk_res.at("vignettes", default: (:))
    vmap.at(key, default: none)
  } else {
    none
  }
  let acc_ov = if farbe != auto and farbe != none and str(farbe) != "akzent" and str(farbe) != "auto" {
    str(farbe)
  } else {
    none
  }
  if svg != none {
    box(baseline: 15%, image(_sm_sk_svg_bytes(svg, is_html, accent_override: acc_ov), height: hoehe, width: breite))
  } else {
    text(fill: _sm_resolve_sk_col(farbe))[◈]
  }
}

#let _prosa_scope = (
  bild: bild,
  bildreihe: bildreihe,
  umfluss: umfluss,
  vollbild: vollbild,
  vakat: vakat,
  zweispaltig: zweispaltig,
  spaltenumbruch: spaltenumbruch,
  "csv-tabelle": csv-tabelle,
  rezept: rezept,
  "rezept-spalten": rezept-spalten,
  zutat: zutat,
  szene: szene,
  initiale: initiale,
  brief: brief,
  zierkasten: zierkasten,
  zierrahmen: zierrahmen,
  vignette: vignette,
  tiny: tiny,
  scriptsize: scriptsize,
  footnotesize: footnotesize,
  small: small,
  large: large,
  Large: Large,
  LARGE: LARGE,
  huge: huge,
  Huge: Huge,
  gesperrt: gesperrt,
  ins: ins,
  del: del,
  sub: sub,
  mark: mark,
  notiz: notiz,
  lang: lang,
  "ohne-einzug": ohne-einzug,
  einzug: einzug,
  reg: reg,
  gl: gl,
  anker: anker,
  infobox: infobox,
  tabelle: tabelle,
  // Spec 024: Tufte-Marginalien & Historischer Satz
  rand: rand,
  randbild: randbild,
  zeit: zeit,
  glossar: glossar,
  ueber: ueber,
  rubrum: rubrum,
  rubr: rubr,
  alinea: alinea,
  synopse: synopse,
  antiqua: antiqua,
  spitzkolumne: spitzkolumne,
  manicula: manicula,
  // Spec 035: MINT- & Fachsatz-Fallbacks
  chem: chem,
  si: si,
  sparkline: sparkline,
  massstab: massstab,
  inschrift: inschrift,
  // Spec 025: Wissenschafts- & Fachsatz-Erweiterungen (Module A–D)
  rn: rn,
  stelle: stelle,
  rolle: rolle,
  vers: vers,
  glosse: glosse,
  satz: satz,
  definition: definition,
  beispiel: beispiel,
  beweis: beweis,
  variablen: variablen,
  art: art,
  schluessel: schluessel,
  werk: werk,
  fund: fund,
  tafel: tafel,
  vergleich: vergleich,
  "verweis-rand": verweis-rand,
  unsicher: unsicher,
  b: b,
  kreuz: kreuz,
  aufloesung: aufloesung,
  gb: gb,
  akkord: akkord,
  "_sm_chapter_bib": _sm_chapter_bib,
)

// --- 10. Modularer Buch-Bauplan ([[book]]) oder klassisches Kapitel-Fallback ---
#let _sm_render_letter_head() = if _has_letter {
  let l_ret = _letter.at("return_address", default: "")
  let l_rec = _letter.at("recipient", default: "")
  let l_sender = _letter.at("sender_block", default: "")
  let l_phone = _letter.at("phone", default: "")
  let l_email = _letter.at("email", default: "")
  let l_your = _letter.at("your_ref", default: "")
  let l_our = _letter.at("our_ref", default: "")
  let l_date = _letter.at("date", default: "")
  let l_subj = _letter.at("subject", default: "")
  block(height: 45mm, width: 100%)[
    #grid(
      columns: (85mm, 1fr),
      column-gutter: 15mm,
      [
        #if l_ret != "" [
          #text(size: 7.2pt, fill: luma(65), underline(l_ret))
          #v(3mm)
        ] else [
          #v(10mm)
        ]
        #if l_rec != "" [
          #set text(size: 10.5pt)
          #l_rec
        ]
      ],
      [
        #set text(size: 8.5pt, fill: luma(55))
        #if l_sender != "" [
          #l_sender
          #v(2.5mm)
        ]
        #if l_phone != "" [ Tel.: #l_phone \ ]
        #if l_email != "" [ E-Mail: #l_email \ ]
        #if l_your != "" [ Ihr Zeichen: #l_your \ ]
        #if l_our != "" [ Mein Zeichen: #l_our \ ]
        #if l_date != "" [
          #v(2.5mm)
          #text(fill: luma(20), l_date)
        ]
      ],
    )
  ]
  if l_subj != "" {
    v(6mm)
    text(weight: "bold", size: 1.05em, l_subj)
    v(1.2em)
  }
}

#let _sm_render_letter_tail() = if _has_letter {
  let l_sig = _letter.at("signature_path", default: "")
  let l_att = _letter.at("attachments", default: "")
  if l_sig != "" {
    v(4mm)
    image(l_sig, height: 18mm)
  }
  if l_att != "" {
    v(8mm)
    text(weight: "bold", size: 0.92em, "Anlagen")
    linebreak()
    text(size: 0.92em, l_att)
  }
}

#if _has_book_plan {
  let _blocks = _book_plan.at("blocks", default: ())
  let _authors_idx = _book_plan.at("authors_index", default: ())
  let _bib_info = _book_plan.at("bibliography", default: (:))
  let _bib_file = _bib_info.at("file", default: "")
  let _bib_csl = _bib_info.at("csl", default: "")
  let _bib_has_visible = _bib_info.at("has_visible_block", default: false)

  for _b in _blocks {
    let _t = _b.at("type", default: "")
    let _brk = _b.at("break", default: "none")
    let _num = _sm_num_code(_b.at("numbering", default: "inherit"))
    let _rst = _b.at("reset_page", default: false)
    let _title = _b.at("title", default: "")
    let _subtitle = _b.at("subtitle", default: "")
    let _section = _b.at("section", default: "")
    let _path = _b.at("path", default: none)
    let _bib_path = _b.at("bib_path", default: none)
    let _hstyle = _b.at("header_style", default: "simple")
    let _authors = _b.at("authors", default: ())
    let _id = _b.at("id", default: "")
    let _anchor = _b.at("anchor", default: none)
    let _blk_cols_raw = _b.at("columns", default: none)
    let _blk_cols = if _blk_cols_raw != none { calc.max(1, calc.min(2, int(_blk_cols_raw))) } else { page_columns }
    let _blk_gutter = _parse_len(_b.at("column_gutter", default: none), page_column_gutter)
    let _source_file = _b.at("source_file", default: none)
    let _src_str = if _source_file != none { str(_source_file) } else { "" }

    _sm_break(_brk)
    if _num != none { _sm_num_fmt.update(_num) }
    if _rst { counter(page).update(1) }

    let _render_block_body = () => {
      if _t == "schmutztitel" {
        [#metadata(true) <sm-no-header-page>]
        block(width: 100%, above: 25%, below: 2em)[
          #set par(first-line-indent: 0pt, justify: false)
          #align(center, text(size: 1.5em, weight: "medium", tracking: 0.04em, doc_title))
        ]
      } else if _t == "titel" {
        [#metadata(true) <sm-no-header-page>]
        block(width: 100%, above: 20%, below: 2em)[
          #set par(first-line-indent: 0pt, justify: false)
          #align(center)[
            #if doc_editor != "" [
              #text(size: 0.95em, fill: luma(70), doc_editor)
              #v(0.8em)
            ] else if doc_author != "" [
              #text(size: 1.05em, tracking: 0.08em, fill: luma(70), upper(doc_author))
              #v(1.0em)
            ]
            #text(size: 2.1em, weight: "bold", doc_title)
            #if doc_subtitle != "" [
              #v(0.65em)
              #text(size: 1.18em, style: "italic", fill: luma(60), doc_subtitle)
            ]
            #if doc_volume != "" [
              #v(1.4em)
              #text(size: 1.0em, fill: luma(80), doc_volume)
            ]
          ]
        ]
      } else if _t == "impressum" {
        [#metadata(true) <sm-no-header-page>]
        block(width: 100%, above: 1em, below: 1em)[
          #set text(size: 0.88em)
          #set par(first-line-indent: 0pt, justify: false, leading: 0.55em)
          #if _path != none {
            eval(read(_path), mode: "markup", scope: _prosa_scope)
          } else [
            *#doc_title*\
            #if doc_subtitle != "" [#doc_subtitle\ ]
            #if doc_author != "" [Autor: #doc_author\ ]
            #if doc_editor != "" [Herausgabe: #doc_editor\ ]
            #if doc_volume != "" [Band / Ausgabe: #doc_volume\ ]
            #if doc_isbn != "" [ISBN: #doc_isbn\ ]
          ]
        ]
      } else if _t == "inhalt" {
        let _toc_t = if _title != "" { _title } else { "Inhalt" }
        outline(title: _toc_t, indent: 1.4em, depth: 2)
      } else if _t == "infobox" {
        if _path != none {
          block(
            width: 100%,
            above: 1.0em,
            below: 1.0em,
            inset: (x: 0.9em, y: 0.7em),
            fill: luma(246),
            stroke: 0.5pt + luma(200),
            radius: 2pt,
          )[
            #set par(first-line-indent: 0pt)
            #set text(size: 0.92em)
            #eval(read(_path), mode: "markup", scope: _prosa_scope)
          ]
        }
      } else if _t == "autoren" {
        let _aut_t = if _title != "" { _title } else { "Verzeichnis der Autorinnen und Autoren" }
        [#heading(level: 1, numbering: none, _aut_t)]
        set par(first-line-indent: 0pt, justify: false, leading: 0.5em)
        for _a in _authors_idx {
          let _aname = _a.at("name", default: "")
          let _aorte = _a.at("orte", default: ()).join(", ")
          let _aanchors = _a.at("anchors", default: ())
          block(above: 0pt, below: 0.45em)[
            *#_aname*#if _aorte != "" [, #_aorte]
            #if _aanchors.len() > 0 {
              context {
                let pgs = ()
                for _anc in _aanchors {
                  let hits = query(label(_anc))
                  if hits.len() > 0 {
                    pgs.push(counter(page).at(hits.first().location()).first())
                  }
                }
                if pgs.len() > 0 [ — S. #_sm_format_pages(pgs)]
              }
            }
          ]
        }
      } else if _t == "chapter" {
        if fn_numbering == "chapter" {
          counter(footnote).update(0)
        }
        [#metadata(true) <sm-no-header-page>]
        [#metadata((file: _src_str, title: _title)) <sm-chapter-page>]
        if _anchor != none {
          [#metadata(true) #label(_anchor)]
        }
        _sm_cur_chapter.update((title: _title, authors: _sm_format_authors_short(_authors)))

        if _hstyle == "block" {
          let _hdr_box = block(width: 100%, above: 0pt, below: 1.4em)[
            #set par(first-line-indent: 0pt, justify: false)
            #if _section != "" [
              #text(size: 0.8em, tracking: 0.1em, fill: luma(95), upper(_section))
              #v(0.25em)
            ]
            #heading(level: 1, numbering: if heading_numbering == "none" { none } else { heading_numbering }, _title)
            #if _subtitle != "" [
              #v(-0.4em)
              #text(size: 1.08em, style: "italic", fill: luma(55), _subtitle)
              #v(0.3em)
            ]
            #if _authors.len() > 0 [
              #text(size: 0.92em, fill: luma(70), _sm_format_authors_inline(_authors))
            ]
            #v(0.55em)
            #line(length: 100%, stroke: 0.45pt + luma(160))
          ]
          if _blk_cols >= 2 {
            place(top, scope: "parent", float: true, clearance: 1.0em, _hdr_box)
          } else {
            _hdr_box
          }
        } else if _hstyle == "cover" {
          block(width: 100%, above: 24%, below: 2em)[
            #set par(first-line-indent: 0pt, justify: false)
            #align(center)[
              #if _section != "" [
                #text(size: 0.85em, tracking: 0.1em, fill: luma(95), upper(_section))
                #v(0.6em)
              ]
              #heading(level: 1, numbering: if heading_numbering == "none" { none } else { heading_numbering }, _title)
              #if _subtitle != "" [
                #v(0.4em)
                #text(size: 1.1em, style: "italic", fill: luma(55), _subtitle)
              ]
              #if _authors.len() > 0 [
                #v(1.0em)
                #text(size: 0.95em, fill: luma(70), _sm_format_authors_inline(_authors))
              ]
            ]
          ]
          pagebreak()
        }

        if _path != none {
          _sm_render_letter_head()
          if _blk_cols >= 2 and _hstyle == "simple" {
            show heading.where(level: 1): it => {
              place(top, scope: "parent", float: true, clearance: 1.0em, block(width: 100%, it))
            }
            eval(read(_path), mode: "markup", scope: _prosa_scope)
          } else {
            eval(read(_path), mode: "markup", scope: _prosa_scope)
          }
          _sm_render_letter_tail()
        }
        if _bib_path != none {
          eval(read(_bib_path), mode: "markup", scope: _prosa_scope)
        }
      } else if _t == "abbildungen" {
        let _ft = if _title != "" { _title } else { "Abbildungsverzeichnis" }
        outline(title: _ft, target: figure.where(kind: image))
      } else if _t == "tabellen" {
        let _tt = if _title != "" { _title } else { "Tabellenverzeichnis" }
        outline(title: _tt, target: figure.where(kind: table))
      } else if _t == "literatur" {
        if _bib_file != "" {
          let _lt = if _title != "" { _title } else { "Literaturverzeichnis" }
          if _bib_csl != "" {
            bibliography(_bib_file, title: _lt, style: _bib_csl)
          } else {
            bibliography(_bib_file, title: _lt)
          }
        }
      } else if _t == "register" {
        _sm_render_register(_id, _title)
      } else if _t == "glossar" {
        _sm_render_glossar(_b)
      } else if _t == "abkuerzungen" {
        _sm_render_abkuerzungen(_b)
      } else if _t == "bildnachweis" {
        _sm_render_bildnachweis(_b)
      } else if _t == "taxo_verzeichnis" {
        _sm_render_taxo_verzeichnis(_b)
      } else if _t == "zutaten_register" {
        _sm_render_zutaten_register(_title)
      } else if _t == "pagebreak" {
        pagebreak(weak: true)
      } else if _t == "vakat" {
        vakat
      }
    }

    if _blk_cols != page_columns and _t != "vakat" and _t != "pagebreak" {
      page(columns: _blk_cols)[
        #set columns(gutter: _blk_gutter)
        #_sm_active_cols.update(_blk_cols)
        #_render_block_body()
        #_sm_active_cols.update(page_columns)
      ]
    } else {
      _render_block_body()
    }
  }

  // Wenn Zitate im Text stehen, aber kein sichtbares Gesamtverzeichnis eingebunden ist:
  if _bib_file != "" and not _bib_has_visible {
    show bibliography: none
    if _bib_csl != "" {
      bibliography(_bib_file, style: _bib_csl)
    } else {
      bibliography(_bib_file)
    }
  }
} else {
  let _chapters_raw = sys.inputs.at("chapters", default: "")
  let _manuscript_raw = sys.inputs.at("manuscript", default: "")

  _sm_render_letter_head()
  if _chapters_raw != "" {
    let _chapters = json(bytes(_chapters_raw))
    for _path in _chapters {
      eval(read(_path), mode: "markup", scope: _prosa_scope)
    }
  } else if _manuscript_raw != "" {
    eval(read(_manuscript_raw), mode: "markup", scope: _prosa_scope)
  }
  _sm_render_letter_tail()
}
