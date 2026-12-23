// src/markdown/ - Markdown reader for Lexicon Grammaticae.
//
// This module lets the engine ingest Markdown corpora (e.g. the `.mdeb` history
// files) by stripping Markdown down to plain prose and splitting it into
// sentences the Lexicon/Validator can read.
//
// It is wired into the `lexi` binary via `mod markdown;` in src/main.rs and
// drives the shell's `:read <file|dir>` command. It is still pulled into
// examples/markdown.rs via `#[path]` (gated behind the `markdown` feature) for
// non-interactive corpus runs. The reader is dependency-free — no crates beyond
// std — so it cannot perturb the engine's build, and it is strictly read-only
// with respect to the engine.
//
// The parser is deliberately small and hand-rolled (no regex / pulldown-cmark
// dependency). It is tuned for the project's own Markdown dialect, including the
// custom `:Title:` colon-wrapping and `:![image](path):` / `:![audio](path):`
// media embeds, plus `[citation:N]` markers and standard links.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One parsed Markdown document: its front-matter metadata plus the extracted
/// plain-text body and the sentences split out of it.
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// `title:` from the YAML front matter, if present.
    pub title: Option<String>,
    /// `tags:` from the YAML front matter (comma-separated), if present.
    pub tags: Vec<String>,
    /// The body reduced to plain prose, one logical block per line. Retained for
    /// callers that want the raw prose; the shell reads `sentences` instead.
    #[allow(dead_code)]
    pub text: String,
    /// The body split into candidate sentences.
    pub sentences: Vec<String>,
}

impl Document {
    /// Total words across all extracted sentences.
    pub fn word_count(&self) -> usize {
        self.sentences
            .iter()
            .map(|s| s.split_whitespace().count())
            .sum()
    }
}

/// Parse a Markdown string into a [`Document`].
pub fn parse(src: &str) -> Document {
    let (front, body) = split_front_matter(src);
    let (title, tags) = front
        .map(parse_front_matter)
        .unwrap_or((None, Vec::new()));

    let text = strip_markdown(body);
    let mut sentences = Vec::new();
    for line in text.lines() {
        split_sentences_into(line, &mut sentences);
    }

    Document {
        title,
        tags,
        text,
        sentences,
    }
}

/// Read and parse a single Markdown file.
pub fn read_file<P: AsRef<Path>>(path: P) -> io::Result<Document> {
    let src = fs::read_to_string(path)?;
    Ok(parse(&src))
}

/// Recursively read and parse every `*.md` file under `dir`, returning each
/// file's path alongside its parsed document (sorted by path for stable output).
pub fn read_dir<P: AsRef<Path>>(dir: P) -> io::Result<Vec<(PathBuf, Document)>> {
    let mut files = Vec::new();
    collect_md(dir.as_ref(), &mut files)?;
    files.sort();
    let mut out = Vec::with_capacity(files.len());
    for path in files {
        let doc = read_file(&path)?;
        out.push((path, doc));
    }
    Ok(out)
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            // Skip the .git directory of a cloned corpus.
            if path.file_name().map(|n| n == ".git").unwrap_or(false) {
                continue;
            }
            collect_md(&path, out)?;
        } else if path.extension().map(|e| e == "md").unwrap_or(false) {
            out.push(path);
        }
    }
    Ok(())
}

// --- front matter --------------------------------------------------------

/// Split a leading `---\n ... \n---` YAML block off the front of `src`.
/// Returns `(Some(front_matter_body), rest)` when present, else `(None, src)`.
fn split_front_matter(src: &str) -> (Option<&str>, &str) {
    let s = src.strip_prefix('\u{feff}').unwrap_or(src); // tolerate a BOM
    let Some(after) = s.strip_prefix("---") else {
        return (None, src);
    };
    // The opening fence must be its own line.
    let after = match after.strip_prefix('\n') {
        Some(a) => a,
        None => return (None, src),
    };
    // Find the closing fence at the start of a line.
    if let Some(end) = find_closing_fence(after) {
        let front = &after[..end];
        // Skip past the closing "---" line.
        let rest = &after[end..];
        let rest = rest.strip_prefix("---").unwrap_or(rest);
        let rest = rest.strip_prefix('\n').unwrap_or(rest);
        (Some(front), rest)
    } else {
        (None, src)
    }
}

/// Byte offset of a line that is exactly `---`, or None.
fn find_closing_fence(s: &str) -> Option<usize> {
    let mut offset = 0;
    for line in s.split_inclusive('\n') {
        if line.trim_end_matches(['\n', '\r']) == "---" {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

fn parse_front_matter(front: &str) -> (Option<String>, Vec<String>) {
    let mut title = None;
    let mut tags = Vec::new();
    for line in front.lines() {
        if let Some(v) = line.strip_prefix("title:") {
            let v = v.trim();
            if !v.is_empty() {
                title = Some(v.to_string());
            }
        } else if let Some(v) = line.strip_prefix("tags:") {
            tags = v
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
        }
    }
    (title, tags)
}

// --- markdown -> plain text ---------------------------------------------

/// Reduce a Markdown body to plain prose: one non-empty logical block per output
/// line, with headers, tables, media embeds, emphasis, links, and citation
/// markers removed.
fn strip_markdown(body: &str) -> String {
    let mut out: Vec<String> = Vec::new();

    for raw in body.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();

        // Drop table rows/separators and horizontal rules outright.
        if trimmed.starts_with('|') {
            continue;
        }

        // Strip a blockquote marker.
        let trimmed = trimmed.strip_prefix('>').map(str::trim_start).unwrap_or(trimmed);

        // Headers: drop the leading '#'s and the custom `:Title:` colon-wrapping.
        let content = if let Some(h) = trimmed.strip_prefix('#') {
            h.trim_start_matches('#').trim().trim_matches(':').trim()
        } else {
            // Strip a leading list marker ("- ", "* ", "+ ", "1. ").
            strip_list_marker(trimmed)
        };

        // A bold LABEL lead-in is a definition-list term and its definition —
        // two texts, not one sentence:
        //
        //     - **Born:** October 7, 1900, Munich, Kingdom of Bavaria
        //     - **Legitimized Terror:** Gave judicial cover to Nazi crimes, ...
        //
        // Glued together these read as a noun phrase followed by a predicate,
        // which is a grammatical clause, so the validator ACCEPTED them —
        // "Born October 7, 1900, Munich" scored as a sentence. 997 of them in
        // this corpus, 543 of those accepted. It is also what made resolver
        // rules 0-modfr and 0-premod look like they were inventing false
        // accepts; they were not, the reader was handing them a subject and a
        // predicate. Emit the label as its own block, exactly as a `#` heading
        // is emitted as its own block, and let the definition stand alone.
        let blocks = match split_label_leadin(content) {
            Some((label, rest)) => vec![label, rest],
            None => vec![content],
        };
        for block in blocks {
            let cleaned = inline(block);
            let cleaned = cleaned.trim();

            // Keep only blocks that contain real words (drops "::", "---", leftovers).
            if has_alpha(cleaned) {
                out.push(cleaned.to_string());
            }
        }
    }

    out.join("\n")
}

/// Split a leading bold LABEL off a definition-list line, returning
/// `(label, definition)` with the bold markers and the colon removed.
///
/// Both placements of the colon occur in the corpus and both are handled:
/// `**Born:**` (1,050 lines) and `**Born**:` (2 lines).
///
/// Returns None unless there is a definition AFTER the label — a line that is
/// only a label is already a single block and must stay one, and a bold span
/// with no colon is ordinary emphasis ("**Important** work followed") which
/// must never be split.
fn split_label_leadin(content: &str) -> Option<(&str, &str)> {
    let rest = content.strip_prefix("**")?;
    let end = rest.find("**")?;
    let inner = &rest[..end];
    let after = &rest[end + 2..];

    // The colon marks it as a definition term. Inside the bold, or just after.
    let label = match inner.trim_end().strip_suffix(':') {
        Some(l) => {
            // "**Born:**" — the definition is everything after the markers.
            if l.trim().is_empty() {
                return None;
            }
            l.trim()
        }
        None => {
            // "**Born**:" — the colon has to be the next thing on the line.
            let a = after.trim_start();
            if !a.starts_with(':') || inner.trim().is_empty() {
                return None;
            }
            inner.trim()
        }
    };
    let definition = after.trim_start().trim_start_matches(':').trim_start();
    if definition.is_empty() {
        return None;
    }
    Some((label, definition))
}

/// Remove a leading unordered/ordered list marker from a line.
fn strip_list_marker(s: &str) -> &str {
    for m in ["- ", "* ", "+ "] {
        if let Some(rest) = s.strip_prefix(m) {
            return rest.trim_start();
        }
    }
    // Ordered list: digits then ". ".
    let digits: usize = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        if let Some(rest) = s[digits..].strip_prefix(". ") {
            return rest.trim_start();
        }
    }
    s
}

/// Strip inline Markdown: images, links, citation markers, emphasis, and code
/// markers — leaving readable text.
fn inline(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            // Image / media embed: ![alt](url) -> dropped entirely.
            '!' if i + 1 < chars.len() && chars[i + 1] == '[' => {
                if let Some(end) = skip_link(&chars, i + 1) {
                    i = end;
                } else {
                    out.push('!');
                    i += 1;
                }
            }
            // Link, citation, or wiki-link.
            '[' => {
                if let Some(close) = find_from(&chars, i + 1, ']') {
                    let inner: String = chars[i + 1..close].iter().collect();
                    // [text](url) -> text
                    if chars.get(close + 1) == Some(&'(') {
                        if let Some(pclose) = find_from(&chars, close + 2, ')') {
                            if !inner.starts_with("citation:") {
                                out.push_str(inner.trim_matches(['[', ']']));
                            }
                            i = pclose + 1;
                            continue;
                        }
                    }
                    // [citation:N] -> dropped.
                    if inner.starts_with("citation:") {
                        i = close + 1;
                        continue;
                    }
                    // [[wiki]] or bracketed text -> keep the inner text.
                    out.push_str(inner.trim_matches(['[', ']']));
                    i = close + 1;
                } else {
                    out.push('[');
                    i += 1;
                }
            }
            // Emphasis / code markers: drop the marker, keep the text.
            '*' | '_' | '`' => i += 1,
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    // Collapse any runs of whitespace left behind, and drop stray colons that
    // wrapped media embeds (":" + dropped image + ":").
    out.split_whitespace()
        .map(|w| w.trim_matches(':'))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Given the index of a `[` that opens `[..](..)`, return the index just past the
/// closing `)`, or None if it is not a well-formed link.
fn skip_link(chars: &[char], open_bracket: usize) -> Option<usize> {
    let close = find_from(chars, open_bracket + 1, ']')?;
    if chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let pclose = find_from(chars, close + 2, ')')?;
    Some(pclose + 1)
}

fn find_from(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len()).find(|&i| chars[i] == target)
}

// --- sentence splitting --------------------------------------------------

/// Split one line of prose into sentences, appending them to `out`. Sentences
/// end at `.`/`!`/`?` (collapsing runs like "?!" or "...") followed by
/// whitespace or end-of-line.
fn split_sentences_into(line: &str, out: &mut Vec<String>) {
    let chars: Vec<char> = line.chars().collect();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i], '.' | '!' | '?') {
            let mut j = i;
            while j + 1 < chars.len() && matches!(chars[j + 1], '.' | '!' | '?') {
                j += 1;
            }
            let at_boundary = j + 1 >= chars.len() || chars[j + 1].is_whitespace();
            // Don't break after an abbreviation or acronym ("U.S.", "Dr.", "Jr.").
            if at_boundary && chars[j] == '.' && preceding_is_abbreviation(&chars, j) {
                i = j + 1;
                continue;
            }
            if at_boundary {
                push_sentence(&chars[start..=j], out);
                i = j + 1;
                while i < chars.len() && chars[i].is_whitespace() {
                    i += 1;
                }
                start = i;
                continue;
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    if start < chars.len() {
        push_sentence(&chars[start..], out);
    }
}

/// Whether the `.` at `dot` ends an abbreviation/acronym rather than a sentence.
///
/// A DELIBERATE second implementation of `utils::is_abbreviation`, and the only
/// duplicated rule in the engine that is allowed to stay. This module is
/// `#[path]`-included by a dozen examples, so it must not name `crate::`
/// anything — the same include gotcha recorded for `ml::MODEL_PATH`, where
/// `crate` expands to the CONSUMING crate.
///
/// The duplication is made safe rather than tolerated: `agrees_with_utils` in
/// this file's test module (which examples never compile, so it CAN reach
/// `crate::utils`) asserts the two give the same answer across a battery. When
/// the two were first compared their lists had diverged by twenty entries, and
/// the reader kept "Ave." glued while the shell split it — the same prose
/// segmenting differently depending on which door it came in. Add to both, or
/// the test will say so.
fn preceding_is_abbreviation(chars: &[char], dot: usize) -> bool {
    let mut s = dot;
    while s > 0 && !chars[s - 1].is_whitespace() {
        s -= 1;
    }
    let token: String = chars[s..dot].iter().collect();
    if token.is_empty() {
        return false;
    }
    let raw = token.trim_end_matches('.');

    // Known abbreviations, compared without the trailing dot.
    const ABBR: &[&str] = &[
        "mr", "mrs", "ms", "dr", "prof", "rev", "hon", "st", "sr", "jr",
        "lt", "col", "gen", "sgt", "capt", "maj", "cmdr", "adm", "gov", "sen", "rep",
        "vs", "etc", "eg", "ie", "cf", "al",
        "ave", "blvd", "rd", "mt", "ft", "approx", "est", "inc", "ltd", "co",
    ];
    // Only before a number (utils::NUMBERED_ABBREVIATIONS; this file is
    // #[path]-included elsewhere, so it keeps its own copy).
    const NUMBERED_ABBREVIATIONS: &[&str] = &["no", "vol", "pp", "fig"];
    if ABBR.contains(&raw.to_ascii_lowercase().as_str()) {
        return true;
    }
    // "No. 5", "Fig. 3", "Vol. 2", "pp. 12": abbreviations only before a
    // number. "No. A boy is a mammal." is two sentences.
    if NUMBERED_ABBREVIATIONS.contains(&raw.to_ascii_lowercase().as_str()) {
        let next = chars[dot + 1..].iter().find(|c| !c.is_whitespace());
        return next.is_some_and(|c| c.is_ascii_digit());
    }

    // A single UPPERCASE initial: "Franklin D. Roosevelt".
    if raw.chars().count() == 1 && raw.chars().next().is_some_and(|c| c.is_uppercase()) {
        return true;
    }

    // A dotted acronym: a period with a letter directly after it, inside the
    // token. This is what separates "U.S." from an ellipsis, whose periods are
    // all trailing.
    let t: Vec<char> = token.chars().collect();
    t.windows(2).any(|w| w[0] == '.' && w[1].is_alphabetic())
}

fn push_sentence(slice: &[char], out: &mut Vec<String>) {
    let s: String = slice.iter().collect();
    let s = s.trim().to_string();
    if has_alpha(&s) {
        out.push(s);
    }
}

fn has_alpha(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two implementations of the abbreviation rule must agree.
    ///
    /// `preceding_is_abbreviation` cannot call `utils::is_abbreviation`, because
    /// this module is `#[path]`-included by examples where `crate` means the
    /// example. A test module is never compiled for those includes, so this is
    /// the one place that CAN see both — which makes it the only thing standing
    /// between the two copies and the twenty-entry divergence they had before.
    #[test]
    fn agrees_with_utils() {
        let battery = [
            "Dr. King spoke there.",
            "Martin Luther King Jr. died in 1968.",
            "She works for the U.S. government.",
            "Franklin D. Roosevelt was president.",
            "His son, Edward G. Robinson, was famous. He acted.",
            "I waited... then I left.",
            "The cat vs. the dog is an old story.",
            "He bought milk, bread, etc. yesterday.",
            "I am interested. Where does my name originate?",
            "The answer is 3.14 exactly.",
            "She lay in honor in the U.S. Capitol. Then she rested.",
            "Meet me on Ave. Q at noon.",
            "See No. 5 and Fig. 3 there.",
            "No. A boy is a mammal.",
        ];
        for line in battery {
            let chars: Vec<char> = line.chars().collect();
            for (i, c) in chars.iter().enumerate() {
                if *c != '.' {
                    continue;
                }
                assert_eq!(
                    preceding_is_abbreviation(&chars, i),
                    crate::utils::is_abbreviation(&chars, i),
                    "disagreement at byte {i} of {line:?} — the two abbreviation \
                     lists have drifted; update BOTH"
                );
            }
        }
    }

    #[test]
    fn front_matter_and_body() {
        let src = "---\ntitle: Rosa Parks\ntags: a, b, c\n---\n# :Rosa Parks:\n\n\tShe refused to move. The bus was full.\n";
        let doc = parse(src);
        assert_eq!(doc.title.as_deref(), Some("Rosa Parks"));
        assert_eq!(doc.tags, vec!["a", "b", "c"]);
        // Header text kept, media/markup stripped, two sentences split out.
        assert!(doc.sentences.iter().any(|s| s == "Rosa Parks"));
        assert!(doc.sentences.iter().any(|s| s == "She refused to move."));
        assert!(doc.sentences.iter().any(|s| s == "The bus was full."));
    }

    #[test]
    fn strips_inline_markup() {
        let s = inline("a **bold** word, a [link](http://x), an ![img](y.png) and [citation:3].");
        assert_eq!(s, "a bold word, a link, an and .");
    }

    #[test]
    fn abbreviations_do_not_split_sentences() {
        let mut out = Vec::new();
        split_sentences_into("She lay in honor in the U.S. Capitol. Then she rested.", &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], "She lay in honor in the U.S. Capitol.");
        let mut out2 = Vec::new();
        split_sentences_into("Martin Luther King, Jr. led the march.", &mut out2);
        assert_eq!(out2.len(), 1);
    }

    #[test]
    fn single_letter_initials_do_not_split_sentences() {
        // "Edward G. Robinson" used to split after "G.", leaving truncated
        // fragments like "His son, Edward G." in the corpus.
        let mut out = Vec::new();
        split_sentences_into("His son, Edward G. Robinson, was famous. He acted.", &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0], "His son, Edward G. Robinson, was famous.");
    }

    #[test]
    fn a_bold_label_lead_in_is_split_from_its_definition() {
        // A definition-list term and its definition are two texts. Glued, they
        // read as a noun phrase plus a predicate — a grammatical clause — so
        // the validator ACCEPTED them: 997 of these in the corpus, 543 scored
        // valid. "Born October 7, 1900, Munich" is not a sentence.
        let text = strip_markdown("- **Born:** October 7, 1900, Munich");
        assert_eq!(text, "Born\nOctober 7, 1900, Munich");

        // The colon outside the bold occurs too, and means the same thing.
        let text = strip_markdown("- **Born**: October 7, 1900");
        assert_eq!(text, "Born\nOctober 7, 1900");

        // Nested list markers are stripped before the label is looked for.
        let text = strip_markdown("  * **Mass Murderer:** In Warsaw, he became a killer.");
        assert_eq!(text, "Mass Murderer\nIn Warsaw, he became a killer.");
    }

    #[test]
    fn ordinary_emphasis_is_never_split() {
        // The COLON is what marks a definition term. Without it a bold span is
        // ordinary emphasis and splitting there would shred running prose.
        let text = strip_markdown("- **Important** work followed the war.");
        assert_eq!(text, "Important work followed the war.");

        // A label with no definition after it is already one block.
        let text = strip_markdown("- **Just a label:**");
        assert_eq!(text, "Just a label");

        // Emphasis mid-sentence is not a lead-in at all.
        let text = strip_markdown("Prose that mentions **bold** words stays whole.");
        assert_eq!(text, "Prose that mentions bold words stays whole.");
    }

    #[test]
    fn drops_tables_and_media_lines() {
        let body = "| A | B |\n|---|---|\n:![cover](images/c.png):\n\n\tReal prose here.";
        let text = strip_markdown(body);
        assert_eq!(text, "Real prose here.");
    }
}
