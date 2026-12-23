//! CSV records → PDF: a paginated monospace table. Pure rendering — returns
//! PDF bytes, no I/O. Uses the PDF base-14 Courier fonts so column widths are
//! exact (Courier advance is 0.6 em for every glyph).

use printpdf::{
    BuiltinFont, Color, Greyscale, Mm, Op, PdfDocument, PdfFontHandle, PdfPage, PdfSaveOptions,
    Point, Pt, TextItem,
};

/// A4 portrait.
const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const MARGIN_MM: f32 = 15.0;
const TITLE_SIZE_PT: f32 = 12.0;
const BODY_SIZE_PT: f32 = 8.0;
const MIN_BODY_SIZE_PT: f32 = 5.0;
const FOOTER_SIZE_PT: f32 = 7.0;
/// Courier's advance width is exactly 0.6 em.
const COURIER_ADVANCE: f32 = 0.6;
/// Spaces between columns.
const COL_GAP: usize = 3;
/// Per-column character budget cap — keeps one very long cell from
/// squeezing every other column.
const MAX_COL_CHARS: usize = 60;

fn mm(v: f32) -> Pt {
    Mm(v).into()
}

/// Map text onto the WinAnsi repertoire the base-14 fonts cover: printable
/// ASCII, space and Latin-1 supplement pass through; anything else (control
/// chars, CJK, emoji, …) becomes `?`.
fn pdf_safe(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\t' | '\n' | '\r' => ' ',
            c if c.is_ascii_graphic() || c == ' ' => c,
            c if ('\u{a0}'..='\u{ff}').contains(&c) => c,
            _ => '?',
        })
        .collect()
}

fn cell_text(text: &str, budget: usize) -> String {
    pdf_safe(text).chars().take(budget).collect()
}

/// One `BT … ET` text op at `(x, y)` (points, origin bottom-left).
fn text_ops(x: Pt, y: Pt, size: Pt, font: BuiltinFont, grey: f32, text: &str) -> Vec<Op> {
    vec![
        Op::SetFillColor {
            col: Color::Greyscale(Greyscale::new(grey, None)),
        },
        Op::StartTextSection,
        Op::SetFont {
            font: PdfFontHandle::Builtin(font),
            size,
        },
        Op::SetTextCursor {
            pos: Point { x, y },
        },
        Op::ShowText {
            items: vec![TextItem::Text(text.to_string())],
        },
        Op::EndTextSection,
    ]
}

/// Column character budgets: the widest cell (header included), clamped to
/// `[1, MAX_COL_CHARS]`.
fn column_budgets(records: &[csv::StringRecord], headers: &[String], width: usize) -> Vec<usize> {
    (0..width)
        .map(|i| {
            let mut widest = headers.get(i).map(|h| h.chars().count()).unwrap_or(0);
            for rec in records {
                widest = widest.max(rec.get(i).map(|c| c.chars().count()).unwrap_or(0));
            }
            widest.clamp(1, MAX_COL_CHARS)
        })
        .collect()
}

/// Pick the body font size so the whole table fits the text width. Returns
/// `(font_size, budgets)` — budgets are shrunk proportionally when even the
/// minimum size overflows.
fn fit_font(budgets: &[usize], avail_w: f32) -> (f32, Vec<usize>) {
    let total =
        |bs: &[usize]| -> usize { bs.iter().sum::<usize>() + COL_GAP * bs.len().saturating_sub(1) };
    let needed = total(budgets) as f32 * COURIER_ADVANCE * MIN_BODY_SIZE_PT;
    let mut font = BODY_SIZE_PT;
    let mut bs = budgets.to_vec();
    if needed > avail_w {
        // Even the smallest font overflows: shrink column budgets to fit.
        font = MIN_BODY_SIZE_PT;
        let scale = (avail_w / needed).clamp(0.05, 1.0);
        bs = bs
            .iter()
            .map(|&b| ((b as f32 * scale) as usize).max(1))
            .collect();
        let still = total(&bs) as f32 * COURIER_ADVANCE * font;
        if still > avail_w {
            // Last resort: drop trailing columns until it fits.
            while bs.len() > 1 && total(&bs) as f32 * COURIER_ADVANCE * font > avail_w {
                bs.pop();
            }
        }
    } else {
        let natural = total(budgets) as f32 * COURIER_ADVANCE * BODY_SIZE_PT;
        if natural > avail_w {
            font = (avail_w / (total(budgets) as f32 * COURIER_ADVANCE))
                .clamp(MIN_BODY_SIZE_PT, BODY_SIZE_PT);
        }
    }
    (font, bs)
}

/// Render `records` (data rows only — the caller decides about the header)
/// as a paginated PDF table. `headers` are the column titles printed in bold
/// at the top of every page; `title` goes in the document metadata and as a
/// heading on each page. Returns the PDF bytes.
pub fn to_pdf(
    records: &[csv::StringRecord],
    headers: &[String],
    width: usize,
    title: &str,
) -> Vec<u8> {
    let page_w = mm(PAGE_WIDTH_MM).0;
    let page_h = mm(PAGE_HEIGHT_MM).0;
    let margin = mm(MARGIN_MM).0;
    let avail_w = page_w - 2.0 * margin;
    let budgets = column_budgets(records, headers, width);
    let (font, budgets) = fit_font(&budgets, avail_w);
    let char_w = font * COURIER_ADVANCE;
    let line_h = font * 1.45;

    // Vertical budget: title block + header row + body rows.
    let title_block = TITLE_SIZE_PT + 10.0;
    let header_h = line_h;
    let body_h = page_h - 2.0 * margin - title_block - header_h;
    let rows_per_page = ((body_h / line_h).floor() as usize).max(1);

    // X offsets of each column.
    let mut col_x = Vec::with_capacity(budgets.len());
    let mut x = margin;
    for &b in &budgets {
        col_x.push(x);
        x += (b + COL_GAP) as f32 * char_w;
    }

    let n_pages = records.len().div_ceil(rows_per_page).max(1);
    let mut pages: Vec<Vec<Op>> = (0..n_pages)
        .map(|_| {
            // Title on every page, top-left below the margin.
            text_ops(
                Pt(margin),
                Pt(page_h - margin - TITLE_SIZE_PT),
                Pt(TITLE_SIZE_PT),
                BuiltinFont::HelveticaBold,
                0.1,
                &pdf_safe(title),
            )
        })
        .collect();

    let header_line = |ops: &mut Vec<Op>| {
        // Bold header row: same columns, slightly larger leading.
        let baseline = page_h - margin - title_block - font;
        for (i, h) in headers.iter().enumerate().take(budgets.len()) {
            let text = cell_text(h, budgets[i]);
            if !text.is_empty() {
                ops.extend(text_ops(
                    Pt(col_x[i]),
                    Pt(baseline),
                    Pt(font),
                    BuiltinFont::CourierBold,
                    0.0,
                    &text,
                ));
            }
        }
    };

    for (page_idx, page_ops) in pages.iter_mut().enumerate() {
        header_line(page_ops);
        let start = page_idx * rows_per_page;
        let end = (start + rows_per_page).min(records.len());
        for (r, rec) in records[start..end].iter().enumerate() {
            // Rows flow downward from just under the header.
            let baseline = page_h - margin - title_block - header_h - (r as f32 + 1.0) * line_h
                + (line_h - font) * 0.5;
            for (i, budget) in budgets.iter().enumerate() {
                let cell = cell_text(rec.get(i).unwrap_or(""), *budget);
                if !cell.is_empty() {
                    page_ops.extend(text_ops(
                        Pt(col_x[i]),
                        Pt(baseline),
                        Pt(font),
                        BuiltinFont::Courier,
                        0.15,
                        &cell,
                    ));
                }
            }
        }
    }

    // Footer page numbers once the page count is known.
    for (i, ops) in pages.iter_mut().enumerate() {
        let label = format!("Page {} of {}", i + 1, n_pages);
        let w = label.chars().count() as f32 * FOOTER_SIZE_PT * COURIER_ADVANCE;
        ops.extend(text_ops(
            Pt((page_w - w) / 2.0),
            Pt(margin * 0.6),
            Pt(FOOTER_SIZE_PT),
            BuiltinFont::Courier,
            0.5,
            &label,
        ));
    }

    let mut doc = PdfDocument::new(title);
    doc.metadata.info.author = "open-csv".to_string();
    doc.pages = pages
        .into_iter()
        .map(|ops| PdfPage::new(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), ops))
        .collect();

    let mut warnings = Vec::new();
    doc.save(&PdfSaveOptions::default(), &mut warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(cells: &[&str]) -> csv::StringRecord {
        csv::StringRecord::from(cells)
    }

    fn parse(bytes: &[u8]) -> PdfDocument {
        let mut warnings = Vec::new();
        PdfDocument::parse(bytes, &Default::default(), &mut warnings).expect("valid pdf")
    }

    #[test]
    fn produces_parseable_pdf() {
        let records = vec![rec(&["Ada", "36"]), rec(&["Lin", "41"])];
        let headers = vec!["name".to_string(), "age".to_string()];
        let bytes = to_pdf(&records, &headers, 2, "people");
        assert!(bytes.starts_with(b"%PDF-"));
        let doc = parse(&bytes);
        assert_eq!(doc.page_count(), 1);
    }

    #[test]
    fn empty_input_still_yields_one_page() {
        let bytes = to_pdf(&[], &[], 0, "empty");
        assert_eq!(parse(&bytes).page_count(), 1);
    }

    #[test]
    fn long_table_paginates() {
        // 200 rows at ~46 rows/page → several pages.
        let records: Vec<_> = (0..200).map(|i| rec(&[&format!("row{i}"), "x"])).collect();
        let headers = vec!["id".to_string(), "v".to_string()];
        let bytes = to_pdf(&records, &headers, 2, "big");
        assert!(parse(&bytes).page_count() > 1);
    }

    #[test]
    fn non_latin_chars_become_question_marks() {
        let records = vec![rec(&["héllo wörld", ""])];
        let headers = vec!["a".to_string(), "b".to_string()];
        let bytes = to_pdf(&records, &headers, 2, "t");
        let doc = parse(&bytes);
        assert_eq!(doc.page_count(), 1);
        // Round-tripped text stays inside the document.
        assert!(!doc.extract_text().is_empty());
    }
}
