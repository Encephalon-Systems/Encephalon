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

        let toks = tokens(&paragraph);
        // Width of everything from token `i` to the paragraph's end.
        let rest_w = |i: usize| toks[i..].iter().map(|(t, _, _)| t.width()).sum::<usize>();
        for (i, (tok, style, space)) in toks.iter().cloned().enumerate() {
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
            // A gap of two or more spaces separates COLUMNS ("example    what
            // it does"). A column that will not finish on this line starts the
            // next one whole, instead of leaving its first word stranded at
            // the right edge.
            // Only when the next line starts further LEFT: under a label's
            // hanging indent the column would begin at the same place, and
            // moving it down would just leave the label alone on its line.
            let column_break = pending_w >= 2
                && cw + pending_w + rest_w(i) > width
                && prefix_width(rest) < cw + pending_w;
            if content && (cw + pending_w + w > width || column_break) {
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
    fn a_column_that_does_not_fit_moves_down_whole() {
        let segs = vec![("  :resume    pick up a conversation".to_string(), Style::default())];
        let lines = wrap(&segs, 24, &[], &[Span::raw("    ")]);
        assert_eq!(text(&lines), vec!["  :resume", "    pick up a", "    conversation"]);
        // One space is not a column gap: ordinary prose still fills the line.
        let segs = vec![("pick up a conversation".to_string(), Style::default())];
        assert_eq!(text(&wrap(&segs, 12, &[], &[]))[0], "pick up a");
        // Under a label's hanging indent the value stays beside its label.
        let segs = vec![("is:  a canine and a mammal".to_string(), Style::default())];
        let lines = wrap(&segs, 16, &[], &[Span::raw("     ")]);
        assert_eq!(text(&lines), vec!["is:  a canine", "     and a", "     mammal"]);
    }

    #[test]
    fn newlines_force_breaks_and_blank_lines_survive() {
        let segs = vec![("a\n\nb".to_string(), Style::default())];
        assert_eq!(text(&wrap(&segs, 10, &[], &[])), vec!["a", "", "b"]);
    }
}
