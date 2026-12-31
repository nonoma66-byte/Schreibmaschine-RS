use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{
    escape_typst_cell_text, extract_docx_tables, extract_odt_tables, extract_office_tables,
    infer_safe_header_rows, normalize_spans, sanitize_spans_for_header,
    span_crosses_header_boundary, unescape_typst_cell_text, TableSpanDto, ALIGN_CENTER,
    ALIGN_DEFAULT, ALIGN_LEFT, ALIGN_RIGHT,
};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_file(prefix: &str, ext: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("{prefix}_{}_{}.{ext}", std::process::id(), n))
}

fn write_zip_with_entry(path: &PathBuf, entry_name: &str, content: &str) {
    let f = File::create(path).unwrap();
    let mut zw = ZipWriter::new(f);
    zw.start_file(entry_name, SimpleFileOptions::default())
        .unwrap();
    zw.write_all(content.as_bytes()).unwrap();
    zw.finish().unwrap();
}

#[test]
fn span_normalization_and_header_boundary_guards() {
    let raw = vec![
        TableSpanDto {
            row: 0,
            col: 0,
            rowspan: 2,
            colspan: 2,
        },
        // Überlappt (0,0)-(1,1) -> muss verworfen werden
        TableSpanDto {
            row: 1,
            col: 1,
            rowspan: 2,
            colspan: 2,
        },
        // 1x1 -> muss verworfen werden
        TableSpanDto {
            row: 2,
            col: 0,
            rowspan: 1,
            colspan: 1,
        },
        // Außerhalb der Grenze -> wird geklemmt
        TableSpanDto {
            row: 2,
            col: 2,
            rowspan: 5,
            colspan: 5,
        },
    ];
    let norm = normalize_spans(&raw, 4, 4);
    assert_eq!(norm.len(), 2);
    assert_eq!(norm[0].rowspan, 2);
    assert_eq!(norm[0].colspan, 2);
    assert_eq!(norm[1].rowspan, 2);
    assert_eq!(norm[1].colspan, 2);

    assert!(span_crosses_header_boundary(&norm, 1));
    assert!(!span_crosses_header_boundary(&norm, 2));

    let safe = sanitize_spans_for_header(&norm, 1);
    assert_eq!(safe.len(), 2);
    assert_eq!(safe[0].rowspan, 1);
    assert_eq!(safe[0].colspan, 2);

    assert_eq!(infer_safe_header_rows(1, &norm, 4, 4), 2);
}

#[test]
fn typst_cell_escaping_and_unescaping_roundtrip() {
    let samples = [
        ("*fett* und _kursiv_", "*fett* und _kursiv_"),
        ("*_beides_*", "*_beides_*"),
        ("Geb. *1892", "Geb. \\*1892"),
        ("datei_name_1", "datei\\_name\\_1"),
        ("https://example.org", "https:\\//example.org"),
        ("Wert #1 $2 @3 <4> [5] `6`", "Wert \\#1 \\$2 \\@3 \\<4\\> \\[5\\] \\`6\\`"),
        ("- Punkt", "\\- Punkt"),
        ("Zeile 1\nZeile 2", "Zeile 1\\ Zeile 2"),
        ("Pfad a\\\\b", "Pfad a\\\\b"),
    ];

    for (input, expected_esc) in samples {
        let esc = escape_typst_cell_text(input);
        assert_eq!(esc, expected_esc, "escape mismatch for {input:?}");
        let back = unescape_typst_cell_text(&esc);
        let expected_back = input.replace('\n', "\\ ");
        assert_eq!(back, expected_back, "roundtrip mismatch for {input:?}");
    }
}

#[test]
fn docx_table_extraction_preserves_spans_headers_alignment_and_styles() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:tbl>
      <w:tr>
        <w:trPr><w:tblHeader/></w:trPr>
        <w:tc>
          <w:tcPr><w:gridSpan w:val="2"/></w:tcPr>
          <w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Gruppe</w:t></w:r></w:p>
        </w:tc>
        <w:tc>
          <w:tcPr><w:vMerge w:val="restart"/></w:tcPr>
          <w:p><w:pPr><w:jc w:val="right"/></w:pPr><w:r><w:rPr><w:i/></w:rPr><w:t>Wert</w:t></w:r></w:p>
        </w:tc>
      </w:tr>
      <w:tr>
        <w:trPr><w:tblHeader/></w:trPr>
        <w:tc>
          <w:p><w:pPr><w:jc w:val="left"/></w:pPr><w:r><w:t>A</w:t></w:r></w:p>
        </w:tc>
        <w:tc>
          <w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:t>B</w:t></w:r></w:p>
        </w:tc>
        <w:tc>
          <w:tcPr><w:vMerge/></w:tcPr>
          <w:p/>
        </w:tc>
      </w:tr>
      <w:tr>
        <w:tc>
          <w:p><w:r><w:t>Zeile 1</w:t><w:br/><w:t>Zeile 2</w:t></w:r></w:p>
        </w:tc>
        <w:tc>
          <w:p><w:r><w:rPr><w:b/><w:i/></w:rPr><w:t>Ampersand &amp; Co</w:t></w:r></w:p>
        </w:tc>
        <w:tc>
          <w:p><w:pPr><w:jc w:val="right"/></w:pPr><w:r><w:t>42</w:t></w:r></w:p>
        </w:tc>
      </w:tr>
    </w:tbl>
  </w:body>
</w:document>"#;

    let path = temp_file("sm027_docx", "docx");
    write_zip_with_entry(&path, "word/document.xml", xml);

    let tables = extract_docx_tables(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    assert_eq!(tables.len(), 1);
    let t = &tables[0];
    assert_eq!(t.header_rows, 2);
    assert_eq!(t.rows.len(), 3);
    assert_eq!(t.rows[0], vec!["*Gruppe*", "", "_Wert_"]);
    assert_eq!(t.rows[1], vec!["A", "B", ""]);
    assert_eq!(t.rows[2], vec!["Zeile 1\\ Zeile 2", "*_Ampersand & Co_*", "42"]);
    assert_eq!(t.alignments, vec![ALIGN_LEFT, ALIGN_CENTER, ALIGN_RIGHT]);
    assert!(t.spans.contains(&TableSpanDto {
        row: 0,
        col: 0,
        rowspan: 1,
        colspan: 2
    }));
    assert!(t.spans.contains(&TableSpanDto {
        row: 0,
        col: 2,
        rowspan: 2,
        colspan: 1
    }));
}

#[test]
fn odt_table_extraction_ignores_trailing_repeated_empty_cells() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content
  xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
  xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
  xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0">
  <office:body>
    <office:text>
      <table:table table:name="Tabelle1">
        <table:table-header-rows>
          <table:table-row>
            <table:table-cell table:number-columns-spanned="2">
              <text:p>Übersicht</text:p>
            </table:table-cell>
            <table:covered-table-cell/>
            <table:table-cell table:number-columns-repeated="50"/>
          </table:table-row>
        </table:table-header-rows>
        <table:table-row>
          <table:table-cell><text:p>Links</text:p></table:table-cell>
          <table:table-cell><text:p>Eins<text:line-break/>Zwei</text:p></table:table-cell>
          <table:table-cell table:number-columns-repeated="50"/>
        </table:table-row>
      </table:table>
    </office:text>
  </office:body>
</office:document-content>"#;

    let path = temp_file("sm027_odt", "odt");
    write_zip_with_entry(&path, "content.xml", xml);

    let tables = extract_odt_tables(&path).unwrap();
    let tables_via_dispatch = extract_office_tables(&path).unwrap();
    let _ = std::fs::remove_file(&path);

    assert_eq!(tables, tables_via_dispatch);
    assert_eq!(tables.len(), 1);
    let t = &tables[0];
    assert_eq!(t.header_rows, 1);
    assert_eq!(t.rows.len(), 2);
    assert_eq!(t.rows[0].len(), 2);
    assert_eq!(t.rows[0], vec!["Übersicht", ""]);
    assert_eq!(t.rows[1], vec!["Links", "Eins\\ Zwei"]);
    assert_eq!(t.alignments, vec![ALIGN_DEFAULT, ALIGN_DEFAULT]);
    assert_eq!(
        t.spans,
        vec![TableSpanDto {
            row: 0,
            col: 0,
            rowspan: 1,
            colspan: 2
        }]
    );
}
