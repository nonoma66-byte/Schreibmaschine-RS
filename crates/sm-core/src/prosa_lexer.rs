/// Typ eines Abschnitts im Prosa-Typst-Quelltext.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    Prose,
    LineComment,
    BlockComment,
    RawBlock,
    RawInline,
    MathBlock,
    MathInline,
    TypstCall,
    TypstString,
}

/// Ein halb-offener Byte-Bereich `[start, end)` innerhalb des Quelltexts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexSpan {
    pub kind: SpanKind,
    pub start: usize,
    pub end: usize,
}

fn push_span(out: &mut Vec<LexSpan>, kind: SpanKind, start: usize, end: usize) {
    if end <= start {
        return;
    }
    if kind == SpanKind::Prose {
        if let Some(last) = out.last_mut() {
            if last.kind == SpanKind::Prose && last.end == start {
                last.end = end;
                return;
            }
        }
    }
    out.push(LexSpan { kind, start, end });
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn scan_string(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut i = start + 1;
    while i < len {
        match bytes[i] {
            b'\\' => {
                i = (i + 2).min(len);
            }
            b'"' => {
                return i + 1;
            }
            _ => {
                i += 1;
            }
        }
    }
    len
}

fn scan_block_comment(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut i = start + 2;
    let mut depth = 1usize;
    while i < len {
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    len
}

fn scan_line_comment(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    let mut i = start + 2;
    while i < len && bytes[i] != b'\n' && bytes[i] != b'\r' {
        i += 1;
    }
    i
}

fn count_char(bytes: &[u8], start: usize, ch: u8) -> usize {
    let mut n = 0;
    while start + n < bytes.len() && bytes[start + n] == ch {
        n += 1;
    }
    n
}

fn scan_raw(bytes: &[u8], start: usize) -> (SpanKind, usize) {
    let len = bytes.len();
    let tick_count = count_char(bytes, start, b'`');
    let is_block = tick_count >= 3;
    let mut i = start + tick_count;
    while i < len {
        if bytes[i] == b'`' {
            let run = count_char(bytes, i, b'`');
            if run >= tick_count {
                return (
                    if is_block {
                        SpanKind::RawBlock
                    } else {
                        SpanKind::RawInline
                    },
                    i + tick_count,
                );
            }
            i += run;
        } else {
            i += 1;
        }
    }
    (
        if is_block {
            SpanKind::RawBlock
        } else {
            SpanKind::RawInline
        },
        len,
    )
}

fn scan_math(bytes: &[u8], start: usize) -> (SpanKind, usize) {
    let len = bytes.len();
    let next_is_space = start + 1 < len && matches!(bytes[start + 1], b' ' | b'\t' | b'\r' | b'\n');
    let mut has_newline = false;
    let mut i = start + 1;
    while i < len {
        match bytes[i] {
            b'\\' => {
                i = (i + 2).min(len);
            }
            b'\n' => {
                has_newline = true;
                i += 1;
            }
            b'$' => {
                let is_block = next_is_space || has_newline;
                return (
                    if is_block {
                        SpanKind::MathBlock
                    } else {
                        SpanKind::MathInline
                    },
                    i + 1,
                );
            }
            _ => {
                i += 1;
            }
        }
    }
    let is_block = next_is_space || has_newline;
    (
        if is_block {
            SpanKind::MathBlock
        } else {
            SpanKind::MathInline
        },
        len,
    )
}

fn lex_range(bytes: &[u8], start: usize, end: usize, stop_at_bracket: bool, out: &mut Vec<LexSpan>) -> usize {
    let mut i = start;
    let mut prose_start = start;
    let mut content_bracket_depth: usize = 0;

    while i < end {
        let b = bytes[i];

        if b == b'\\' && i + 1 < end {
            // Backslash-Escape (z. B. \#, \$, \/, \\) bleibt Prosa
            let next_len = utf8_char_len(bytes[i + 1]);
            i = (i + 1 + next_len).min(end);
            continue;
        }

        if stop_at_bracket {
            if b == b'[' {
                content_bracket_depth += 1;
                i += 1;
                continue;
            }
            if b == b']' {
                if content_bracket_depth == 0 {
                    push_span(out, SpanKind::Prose, prose_start, i);
                    return i;
                }
                content_bracket_depth -= 1;
                i += 1;
                continue;
            }
        }

        // Zeilenkommentar //
        if b == b'/' && i + 1 < end && bytes[i + 1] == b'/' {
            push_span(out, SpanKind::Prose, prose_start, i);
            let comment_end = scan_line_comment(bytes, i).min(end);
            push_span(out, SpanKind::LineComment, i, comment_end);
            i = comment_end;
            prose_start = i;
            continue;
        }

        // Verschachtelbarer Blockkommentar /* ... */
        if b == b'/' && i + 1 < end && bytes[i + 1] == b'*' {
            push_span(out, SpanKind::Prose, prose_start, i);
            let comment_end = scan_block_comment(bytes, i).min(end);
            push_span(out, SpanKind::BlockComment, i, comment_end);
            i = comment_end;
            prose_start = i;
            continue;
        }

        // Raw-Block / Inline-Raw (` / ```)
        if b == b'`' {
            push_span(out, SpanKind::Prose, prose_start, i);
            let (kind, raw_end) = scan_raw(bytes, i);
            let clamped = raw_end.min(end);
            push_span(out, kind, i, clamped);
            i = clamped;
            prose_start = i;
            continue;
        }

        // Mathe-Block / Inline-Mathe ($)
        if b == b'$' {
            push_span(out, SpanKind::Prose, prose_start, i);
            let (kind, math_end) = scan_math(bytes, i);
            let clamped = math_end.min(end);
            push_span(out, kind, i, clamped);
            i = clamped;
            prose_start = i;
            continue;
        }

        // Typst-Aufruf #ident / #ident(...)[...]
        if b == b'#' && i + 1 < end && is_ident_start(bytes[i + 1]) {
            push_span(out, SpanKind::Prose, prose_start, i);
            let call_start = i;
            i += 2;
            while i < end && is_ident_continue(bytes[i]) {
                i += 1;
            }
            push_span(out, SpanKind::TypstCall, call_start, i);

            // Optionale Parameterliste (...) — String-Literale werden als TypstString getrennt
            if i < end && bytes[i] == b'(' {
                let mut depth = 1usize;
                let mut seg_start = i;
                i += 1;
                while i < end && depth > 0 {
                    match bytes[i] {
                        b'"' => {
                            push_span(out, SpanKind::TypstCall, seg_start, i);
                            let str_end = scan_string(bytes, i).min(end);
                            push_span(out, SpanKind::TypstString, i, str_end);
                            i = str_end;
                            seg_start = i;
                        }
                        b'/' if i + 1 < end && bytes[i + 1] == b'/' => {
                            push_span(out, SpanKind::TypstCall, seg_start, i);
                            let c_end = scan_line_comment(bytes, i).min(end);
                            push_span(out, SpanKind::LineComment, i, c_end);
                            i = c_end;
                            seg_start = i;
                        }
                        b'/' if i + 1 < end && bytes[i + 1] == b'*' => {
                            push_span(out, SpanKind::TypstCall, seg_start, i);
                            let c_end = scan_block_comment(bytes, i).min(end);
                            push_span(out, SpanKind::BlockComment, i, c_end);
                            i = c_end;
                            seg_start = i;
                        }
                        b'(' => {
                            depth += 1;
                            i += 1;
                        }
                        b')' => {
                            depth -= 1;
                            i += 1;
                        }
                        _ => {
                            i += 1;
                        }
                    }
                }
                push_span(out, SpanKind::TypstCall, seg_start, i);
            }

            // Ein oder mehrere Content-Blöcke [...][...]: Inhalt wird wieder als Prosa gelext
            while i < end && bytes[i] == b'[' {
                push_span(out, SpanKind::TypstCall, i, i + 1);
                let close_pos = lex_range(bytes, i + 1, end, true, out);
                if close_pos < end && bytes[close_pos] == b']' {
                    push_span(out, SpanKind::TypstCall, close_pos, close_pos + 1);
                    i = close_pos + 1;
                } else {
                    i = close_pos;
                    break;
                }
            }

            prose_start = i;
            continue;
        }

        i += utf8_char_len(b);
    }

    push_span(out, SpanKind::Prose, prose_start, end);
    end
}

fn utf8_char_len(first_byte: u8) -> usize {
    if first_byte < 0x80 {
        1
    } else if first_byte < 0xE0 {
        2
    } else if first_byte < 0xF0 {
        3
    } else {
        4
    }
}

/// Zerlegt Prosa-Typst in sortierte, lückenlose, nicht-überlappende Byte-Spans (`0..src.len()`).
pub fn lex_prosa_typst(src: &str) -> Vec<LexSpan> {
    let mut out = Vec::new();
    lex_range(src.as_bytes(), 0, src.len(), false, &mut out);
    out
}

/// Liefert ausschließlich die Fließtext-Spans (`SpanKind::Prose`) eines Prosa-Typst-Dokuments.
pub fn prose_spans(src: &str) -> Vec<LexSpan> {
    lex_prosa_typst(src)
        .into_iter()
        .filter(|span| span.kind == SpanKind::Prose)
        .collect()
}
