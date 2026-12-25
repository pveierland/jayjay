use std::ops::Range;

use gpui::{
    AnyElement, HighlightStyle, InteractiveElement, IntoElement, ParentElement, SharedString,
    StyledText, div, rgb,
};
use jayjay_core::diff::{DiffSpan, DiffSpanStyle, TAB_SPACES};

use crate::app::theme::Theme;
use crate::ui::primitives::HelpTag;

const REFLOWED_TEXT_FADE: f32 = 0.4;

/// One text element for the whole line: an element per span makes a screenful of code too slow to scroll.
pub fn line_text(
    spans: &[DiffSpan],
    base_fg: u32,
    line_style: DiffSpanStyle,
    reflowed: bool,
    theme: &Theme,
    find_query: Option<&str>,
) -> AnyElement {
    let (text, highlights) =
        highlighted_text(spans, base_fg, line_style, reflowed, theme, find_query);
    let text = SharedString::from(text);
    let line = StyledText::new(text.clone()).with_highlights(highlights);
    match spans.iter().find_map(|span| span.tooltip.as_ref()) {
        Some(tooltip) => div()
            .id(SharedString::from(format!(
                "file-size-{line_style:?}-{tooltip}-{text}"
            )))
            .help(tooltip.clone())
            .child(line)
            .into_any_element(),
        None => line.into_any_element(),
    }
}

fn highlighted_text(
    spans: &[DiffSpan],
    base_fg: u32,
    line_style: DiffSpanStyle,
    reflowed: bool,
    theme: &Theme,
    find_query: Option<&str>,
) -> (String, Vec<(Range<usize>, HighlightStyle)>) {
    let find_match = HighlightStyle {
        color: Some(rgb(theme.find_match_fg).into()),
        background_color: Some(rgb(theme.find_match_bg).into()),
        ..Default::default()
    };
    let mut line = String::new();
    let mut highlights = Vec::with_capacity(spans.len());
    for span in spans {
        let style = HighlightStyle {
            color: Some(rgb(theme.syntax.color(span.token).unwrap_or(base_fg)).into()),
            background_color: word_bg(line_style, span.style, theme).map(|bg| rgb(bg).into()),
            fade_out: reflowed.then_some(REFLOWED_TEXT_FADE),
            ..Default::default()
        };
        // DirectWrite gives a tab no advance.
        let text = span.text.replace('\t', TAB_SPACES);
        let parts = match find_query {
            Some(query) => split_query(&text, query),
            None => vec![(text, false)],
        };
        for (part, is_match) in parts {
            let start = line.len();
            line.push_str(&part);
            highlights.push((start..line.len(), if is_match { find_match } else { style }));
        }
    }
    (line, highlights)
}

/// Splits `text` into runs alternating between non-match and match parts
/// (case-insensitive). Unicode-safe: `text.to_lowercase()` may change byte
/// length per character (e.g. Turkish `İ` → `i\u{307}`), so we maintain a
/// parallel mapping from each byte in the lowered string back to a char
/// boundary in the original `text` and slice using those.
fn split_query(text: &str, query: &str) -> Vec<(String, bool)> {
    let lower_q = query.to_lowercase();
    if lower_q.is_empty() {
        return vec![(text.to_owned(), false)];
    }

    let mut lower_text = String::with_capacity(text.len());
    // For each byte in `lower_text`, record the byte offset in `text` of
    // the source character. The trailing sentinel maps the end of
    // `lower_text` to `text.len()`.
    let mut lower_to_orig: Vec<usize> = Vec::with_capacity(text.len() + 1);
    for (orig_off, ch) in text.char_indices() {
        for lower_ch in ch.to_lowercase() {
            for _ in 0..lower_ch.len_utf8() {
                lower_to_orig.push(orig_off);
            }
            lower_text.push(lower_ch);
        }
    }
    lower_to_orig.push(text.len());

    let mut parts = Vec::new();
    let mut last_orig_end = 0usize;
    let mut lower_cursor = 0usize;
    while lower_cursor < lower_text.len() {
        match lower_text[lower_cursor..].find(&lower_q) {
            Some(rel) => {
                let lower_match_start = lower_cursor + rel;
                let lower_match_end = lower_match_start + lower_q.len();
                let orig_match_start = lower_to_orig[lower_match_start];
                let orig_match_end = lower_to_orig[lower_match_end];
                if orig_match_start > last_orig_end {
                    parts.push((text[last_orig_end..orig_match_start].to_owned(), false));
                }
                parts.push((text[orig_match_start..orig_match_end].to_owned(), true));
                last_orig_end = orig_match_end;
                lower_cursor = lower_match_end;
            }
            None => break,
        }
    }
    if last_orig_end < text.len() {
        parts.push((text[last_orig_end..].to_owned(), false));
    }
    if parts.is_empty() {
        parts.push((text.to_owned(), false));
    }
    parts
}

pub fn word_bg(line_style: DiffSpanStyle, span_style: DiffSpanStyle, theme: &Theme) -> Option<u32> {
    match (line_style, span_style) {
        (DiffSpanStyle::Added, DiffSpanStyle::Added) => Some(theme.diff_added_word_bg),
        (DiffSpanStyle::Removed, DiffSpanStyle::Removed) => Some(theme.diff_removed_word_bg),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use jayjay_core::diff::SyntaxToken;

    use super::*;

    #[test]
    fn ascii_match() {
        let parts = split_query("Hello World", "world");
        assert_eq!(
            parts,
            vec![("Hello ".to_owned(), false), ("World".to_owned(), true)]
        );
    }

    #[test]
    fn no_match_returns_whole_text() {
        let parts = split_query("Hello", "xyz");
        assert_eq!(parts, vec![("Hello".to_owned(), false)]);
    }

    #[test]
    fn turkish_capital_i_does_not_panic() {
        // İ (U+0130) lowercases to "i\u{307}" — different byte length than
        // the original. Older code panicked on the byte mismatch; this
        // should now just not crash and slice on char boundaries.
        let _ = split_query("İstanbul", "i");
        let _ = split_query("İstanbul", "is");
    }

    #[test]
    fn multibyte_mid_string() {
        let parts = split_query("café Café", "café");
        assert_eq!(
            parts,
            vec![
                ("café".to_owned(), true),
                (" ".to_owned(), false),
                ("Café".to_owned(), true),
            ]
        );
    }

    #[test]
    fn a_line_keeps_each_spans_colours_around_tabs_and_find_matches() {
        let theme = Theme::light();
        let span = |text: &str, style| DiffSpan {
            text: text.to_owned(),
            style,
            token: SyntaxToken::Plain,
            tooltip: None,
        };
        let spans = [
            span("\tlet ", DiffSpanStyle::Unchanged),
            span("café", DiffSpanStyle::Added),
        ];
        let (text, highlights) = highlighted_text(
            &spans,
            theme.fg,
            DiffSpanStyle::Added,
            false,
            &theme,
            Some("FÉ"),
        );

        assert_eq!(text, format!("{TAB_SPACES}let café"));
        let painted: Vec<_> = highlights
            .into_iter()
            .map(|(range, style)| (&text[range], style.background_color))
            .collect();
        let bg = |color: u32| Some(rgb(color).into());
        assert_eq!(
            painted,
            [
                (format!("{TAB_SPACES}let ").as_str(), None),
                ("ca", bg(theme.diff_added_word_bg)),
                ("fé", bg(theme.find_match_bg)),
            ]
        );
    }
}
