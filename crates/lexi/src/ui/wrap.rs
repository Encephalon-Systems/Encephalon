//! Word wrapping for styled text, with a hanging indent.
//!
//! Done here rather than by ratatui's `Paragraph::wrap` because the transcript
//! has to know its height IN LINES to scroll, and ratatui only reports that
//! behind an unstable feature. Wrapping ourselves also lets the first line and
//! its continuations carry different prefixes (`◆ ` then two spaces).

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Wrap `segs` to `width` columns. `first` prefixes the first line, `rest`
/// every line after it. A `\n` inside the text forces a break. Leading spaces
/// of each paragraph are kept (they are indentation); spaces where a line was
/// broken are dropped.
pub fn wrap(
    segs: &[(String, Style)],
    width: usize,
    first: &[Span<'static>],
    rest: &[Span<'static>],
) -> Vec<Line<'static>> {
    let prefix_width = |p: &[Span<'static>]| p.iter().map(|s| s.width()).sum::<usize>();

    // Paragraphs, split on explicit newlines.
    let mut paragraphs: Vec<Vec<(String, Style)>> = vec![Vec::new()];
    for (text, style) in segs {
        for (i, part) in text.split('\n').enumerate() {
            if i > 0 {
                paragraphs.push(Vec::new());
            }
            if !part.is_empty() {
                paragraphs.last_mut().expect("never empty").push((part.to_string(), *style));
            }
        }
    }

    let mut out: Vec<Line<'static>> = Vec::new();
    for paragraph in paragraphs {
        let mut cur: Vec<Span<'static>> = if out.is_empty() { first.to_vec() } else { rest.to_vec() };
        let mut cw = prefix_width(&cur);
        let mut content = false;
        let mut keep_leading = true;
        let mut pending: Vec<Span<'static>> = Vec::new();

        for (tok, style, space) in tokens(&paragraph) {
            if space {
                if !content {
                    if keep_leading {
                        cw += tok.width();
                        cur.push(Span::styled(tok, style));
                    }
                } else {
                    pending.push(Span::styled(tok, style));
                }
                continue;
            }
            let pending_w: usize = pending.iter().map(|s| s.width()).sum();
            let w = tok.width();
            if content && cw + pending_w + w > width {
                out.push(Line::from(std::mem::replace(&mut cur, rest.to_vec())));
                cw = prefix_width(rest);
                pending.clear();
                keep_leading = false;
            } else {
                cw += pending_w;
                cur.append(&mut pending);
            }

            // A word wider than the line is broken at the column.
            let mut tok = tok;
            while cw + tok.width() > width && width > cw {
                let (head, tail) = split_at_width(&tok, width - cw);
                if head.is_empty() {
                    break;
                }
                cur.push(Span::styled(head, style));
                out.push(Line::from(std::mem::replace(&mut cur, rest.to_vec())));
                cw = prefix_width(rest);
                keep_leading = false;
                tok = tail;
            }
            cw += tok.width();
            cur.push(Span::styled(tok, style));
            content = true;
        }
        out.push(Line::from(cur));
    }
    out
}

/// Runs of whitespace and of non-whitespace, each with its style.
fn tokens(paragraph: &[(String, Style)]) -> Vec<(String, Style, bool)> {
    let mut out = Vec::new();
    for (text, style) in paragraph {
        let mut buf = String::new();
        let mut buf_space = false;
        for ch in text.chars() {
            let space = ch.is_whitespace();
            if !buf.is_empty() && space != buf_space {
                out.push((std::mem::take(&mut buf), *style, buf_space));
            }
            buf_space = space;
            buf.push(ch);
        }
        if !buf.is_empty() {
            out.push((buf, *style, buf_space));
        }
    }
    out
}

/// The longest prefix of `s` that fits in `cols` columns, and the rest.
fn split_at_width(s: &str, cols: usize) -> (String, String) {
    let mut used = 0;
    for (i, ch) in s.char_indices() {
        let w = ch.width().unwrap_or(0);
        if used + w > cols {
            return (s[..i].to_string(), s[i..].to_string());
        }
        used += w;
    }
    (s.to_string(), String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(lines: &[Line]) -> Vec<String> {
        lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
    }

    #[test]
    fn wraps_with_a_hanging_indent() {
        let segs = vec![("the quick brown fox jumps".to_string(), Style::default())];
        let lines = wrap(&segs, 12, &[Span::raw("◆ ")], &[Span::raw("  ")]);
        assert_eq!(text(&lines), vec!["◆ the quick", "  brown fox", "  jumps"]);
    }

    #[test]
    fn keeps_indentation_and_breaks_long_words() {
        let segs = vec![("  abcdefghij".to_string(), Style::default())];
        let lines = wrap(&segs, 6, &[], &[]);
        assert_eq!(text(&lines), vec!["  abcd", "efghij"]);
    }

    #[test]
    fn newlines_force_breaks_and_blank_lines_survive() {
        let segs = vec![("a\n\nb".to_string(), Style::default())];
        assert_eq!(text(&wrap(&segs, 10, &[], &[])), vec!["a", "", "b"]);
    }
}
