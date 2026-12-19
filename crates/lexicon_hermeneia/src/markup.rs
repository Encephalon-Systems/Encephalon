//! Plain prose out of HTML and Markdown, so a page or a document read from
//! the web is judged on its words and not on its tags.
//!
//! Dependency-free and deliberately small: what the reader needs is the TEXT a
//! person would see, one block per line, with headings, list items and table
//! cells kept apart so the sentence splitter cannot glue a heading onto the
//! prose under it (the bold-label lesson in the engine's markdown reader).
//! Paragraph numbers ("12 The dog ran.") are ordinary text and survive.

/// Whether a text carries HTML or Markdown worth stripping. Plain prose with
/// an asterisk or a "<" in it is left alone.
pub fn has_markup(text: &str) -> bool {
    let low = text.to_ascii_lowercase();
    let html = ["<p", "<div", "<br", "<html", "<body", "<span", "<a ", "<li", "<h1", "<h2", "<h3", "<em>", "<strong>", "<b>", "<i>", "</", "&nbsp;", "&amp;", "&#"]
        .iter()
        .any(|t| low.contains(t));
    let markdown = text.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("# ") || t.starts_with("## ") || t.starts_with("### ") || t.starts_with("```")
            || t.starts_with("> ") || t.starts_with("- ") || t.starts_with("* ") || t.starts_with("|")
    }) || text.contains("**")
        || text.contains("](")
        || text.contains('`');
    html || markdown
}

/// The visible prose of an HTML or Markdown text, one block per line.
pub fn plain(src: &str) -> String {
    let text = if looks_like_html(src) { html(src) } else { src.to_owned() };
    markdown(&text)
}

/// A marked-up turn as one line of prose: markup stripped, each block ended
/// as a sentence so list items and headings do not run together.
pub fn as_turn(src: &str) -> String {
    plain(src)
        .lines()
        .map(|l| {
            let l = l.trim();
            if l.ends_with(['.', '!', '?', ':', '”', '"', ')']) { l.to_owned() } else { format!("{l}.") }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn looks_like_html(src: &str) -> bool {
    let low = src.to_ascii_lowercase();
    low.contains("</") || low.contains("<br") || low.contains("<p") || low.contains("<!doctype") || low.contains("&nbsp;")
}

/// Tags whose CONTENT is never prose.
const HIDDEN: &[&str] = &["script", "style", "head", "noscript", "template", "svg", "nav", "footer", "iframe", "button", "select", "form"];
/// Tags that end a block: a line break in the output.
const BLOCK: &[&str] = &[
    "p", "div", "br", "li", "ul", "ol", "tr", "table", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "section", "article",
    "header", "main", "aside", "pre", "hr", "dd", "dt", "dl", "figcaption", "figure", "title", "td", "th",
];
const HEADING: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6", "title", "th", "dt"];

fn html(src: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    let mut hidden: Option<String> = None;
    let mut heading = false;
    while let Some(lt) = rest.find('<') {
        // Inside script or style, a "<" is code: skip to the closing tag.
        if let Some(h) = hidden.take() {
            let close = format!("</{h}");
            match rest.to_ascii_lowercase().find(&close) {
                Some(i) => {
                    rest = &rest[i..];
                    rest = rest.find('>').map_or("", |g| &rest[g + 1..]);
                    continue;
                }
                None => {
                    rest = "";
                    break;
                }
            }
        }
        if hidden.is_none() {
            out.push_str(&entities(&rest[..lt]));
        }
        rest = &rest[lt..];
        if rest.starts_with("<!--") {
            rest = rest.find("-->").map_or("", |e| &rest[e + 3..]);
            continue;
        }
        let Some(gt) = rest.find('>') else {
            // A stray "<" in text: keep it.
            if hidden.is_none() {
                out.push('<');
            }
            rest = &rest[1..];
            continue;
        };
        let tag = &rest[1..gt];
        rest = &rest[gt + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        if name.is_empty() {
            // "a < b" or "<!doctype": not a tag we render.
            continue;
        }
        if let Some(h) = &hidden {
            if closing && *h == name {
                hidden = None;
            }
            continue;
        }
        if !closing && !tag.ends_with('/') && HIDDEN.contains(&name.as_str()) {
            hidden = Some(name);
            continue;
        }
        if name == "img" {
            // An image's alt text is what a reader would be told.
            if let Some(alt) = attribute(tag, "alt").filter(|a| !a.trim().is_empty()) {
                out.push_str(&entities(&alt));
            }
            continue;
        }
        if BLOCK.contains(&name.as_str()) {
            if closing && heading && HEADING.contains(&name.as_str()) {
                end_heading(&mut out);
                heading = false;
            }
            if !closing && HEADING.contains(&name.as_str()) {
                heading = true;
            }
            out.push('\n');
        } else if name == "td" || name == "th" {
            out.push(' ');
        }
    }
    if hidden.is_none() {
        out.push_str(&entities(rest));
    }
    out
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let low = tag.to_ascii_lowercase();
    let i = low.find(&format!("{name}="))? + name.len() + 1;
    let value = &tag[i..];
    let quote = value.chars().next()?;
    if quote == '"' || quote == '\'' {
        let v = &value[1..];
        Some(v[..v.find(quote)?].to_owned())
    } else {
        Some(value.split_whitespace().next()?.trim_end_matches('/').to_owned())
    }
}

/// A heading is a block of its own: it ends like a sentence, so the splitter
/// never reads it as the subject of the prose after it.
fn end_heading(out: &mut String) {
    let trimmed = out.trim_end().len();
    out.truncate(trimmed);
    if !out.ends_with(['.', '!', '?', ':', '\n']) && !out.is_empty() {
        out.push('.');
    }
}

fn entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let end = rest[1..].find(';').map(|e| e + 1).filter(|&e| e <= 10);
        let decoded = end.and_then(|e| entity(&rest[1..e]));
        match (end, decoded) {
            (Some(e), Some(c)) => {
                out.push_str(c.as_str());
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<String> {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => num.parse().ok()?,
        };
        return char::from_u32(code).map(|c| if c == '\u{a0}' { ' ' } else { c }.to_string());
    }
    let c = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" | "ensp" | "emsp" | "thinsp" => " ",
        "mdash" => "—",
        "ndash" => "–",
        "lsquo" => "‘",
        "rsquo" => "’",
        "ldquo" => "“",
        "rdquo" => "”",
        "hellip" => "…",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "deg" => "°",
        "eacute" => "é",
        "egrave" => "è",
        "aacute" => "á",
        "iacute" => "í",
        "oacute" => "ó",
        "uacute" => "ú",
        "ntilde" => "ñ",
        "uuml" => "ü",
        "ouml" => "ö",
        "auml" => "ä",
        "ccedil" => "ç",
        _ => return None,
    };
    Some(c.to_owned())
}

fn markdown(src: &str) -> String {
    let mut out = Vec::new();
    let mut fence = false;
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        // Code is not prose.
        if fence || line.starts_with("    ") && !t.is_empty() && out.last().is_some_and(|l: &String| l.is_empty()) {
            continue;
        }
        // A rule, a table divider or a reference definition shows nothing.
        if !t.is_empty() && t.chars().all(|c| matches!(c, '-' | '*' | '_' | '=' | '|' | ':' | ' ')) {
            continue;
        }
        if t.starts_with('[') && t.contains("]:") {
            continue;
        }
        let mut t = t;
        let mut heading = false;
        if t.starts_with('#') {
            let rest = t.trim_start_matches('#');
            if rest.starts_with(' ') || rest.is_empty() {
                t = rest.trim();
                heading = true;
            }
        }
        while let Some(r) = t.strip_prefix('>') {
            t = r.trim_start();
        }
        for bullet in ["- ", "* ", "+ "] {
            if let Some(r) = t.strip_prefix(bullet) {
                t = r;
            }
        }
        // "1. item" is a list marker; "1 The dog ran." is a paragraph number.
        if let Some((n, r)) = t.split_once(". ") {
            if !n.is_empty() && n.len() <= 3 && n.chars().all(|c| c.is_ascii_digit()) {
                t = r;
            }
        }
        let mut s = inline(t);
        if t.starts_with('|') || t.ends_with('|') {
            s = s.split('|').map(str::trim).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(". ");
        }
        if heading && !s.is_empty() && !s.ends_with(['.', '!', '?', ':']) {
            s.push('.');
        }
        out.push(s);
    }
    let joined = out.join("\n");
    // Blank runs collapse to one paragraph break.
    let mut result = String::new();
    let mut blank = 0;
    for l in joined.lines() {
        if l.trim().is_empty() {
            blank += 1;
            continue;
        }
        if !result.is_empty() {
            result.push('\n');
        }
        let _ = blank;
        blank = 0;
        result.push_str(l.trim());
    }
    result
}

/// Inline Markdown: links and images keep their words, code its text, and
/// emphasis marks go.
fn inline(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let image = c == '!' && chars.get(i + 1) == Some(&'[');
        if c == '[' || image {
            let open = if image { i + 1 } else { i };
            if let Some(close) = find(&chars, open + 1, ']') {
                let label: String = chars[open + 1..close].iter().collect();
                let next = chars.get(close + 1);
                if next == Some(&'(') {
                    if let Some(end) = find(&chars, close + 2, ')') {
                        out.push_str(&inline(&label));
                        i = end + 1;
                        continue;
                    }
                } else if next == Some(&'[') {
                    if let Some(end) = find(&chars, close + 2, ']') {
                        out.push_str(&inline(&label));
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        match c {
            '`' => {}
            '*' | '_' => {
                // Emphasis marks, not an underscore inside a word.
                let inside = i > 0 && i + 1 < chars.len() && chars[i - 1].is_alphanumeric() && chars[i + 1].is_alphanumeric();
                if c == '_' && inside {
                    out.push(c);
                }
            }
            '~' if chars.get(i + 1) == Some(&'~') => i += 1,
            '\\' if i + 1 < chars.len() => {
                out.push(chars[i + 1]);
                i += 1;
            }
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

fn find(chars: &[char], from: usize, target: char) -> Option<usize> {
    (from..chars.len()).find(|&j| chars[j] == target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_keeps_only_what_a_reader_sees() {
        let page = "<!doctype html><html><head><title>Bees</title><style>p{color:red}</style></head>\
                    <body><nav><a href='/'>Home</a></nav><h1>Why bees matter</h1>\
                    <p>Bees visit <em>flowers</em> &amp; carry pollen.</p><script>var x = 1 < 2;</script>\
                    <p>Farmers&nbsp;need them.<br>Honey is a bonus &mdash; not the point.</p>\
                    <img src='b.png' alt='A bee on a flower'><!-- a comment --></body></html>";
        let text = plain(page);
        assert!(text.contains("Why bees matter."), "{text}");
        assert!(text.contains("Bees visit flowers & carry pollen."), "{text}");
        assert!(text.contains("Farmers need them."), "{text}");
        assert!(text.contains("Honey is a bonus — not the point."), "{text}");
        assert!(text.contains("A bee on a flower"), "{text}");
        for gone in ["color", "var x", "Home", "<", "comment", "&"] {
            assert!(!text.replace("flowers & carry", "").contains(gone), "{gone} in {text}");
        }
    }

    #[test]
    fn markdown_keeps_the_words() {
        let doc = "# The River\n\n1 The **river** rose in [spring](https://x.org).\n\n\
                   > It flooded the `lower` fields.\n\n- Farmers moved\n- Cattle swam\n\n\
                   ```\nlet x = 1;\n```\n\n| Year | Flood |\n|---|---|\n| 1927 | great |\n\n![map](m.png)";
        let text = plain(doc);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "The River.");
        assert_eq!(lines[1], "1 The river rose in spring.");
        assert_eq!(lines[2], "It flooded the lower fields.");
        assert_eq!(lines[3], "Farmers moved");
        assert!(!text.contains("let x"), "{text}");
        assert!(text.contains("Year. Flood") && text.contains("1927. great"), "{text}");
        assert!(text.contains("map"));
    }

    #[test]
    fn plain_prose_is_left_alone() {
        for s in ["The cost was 3 < 4 dollars, said Ann.", "12 She ran home. 13 He did not."] {
            assert!(!has_markup(s), "{s}");
        }
        assert_eq!(plain("12 She ran home. 13 He did not."), "12 She ran home. 13 He did not.");
        assert!(has_markup("<p>Hi</p>") && has_markup("## Title"));
    }
}
