//! What Prolog may never reach (2026-12-25, the user's safeguards: the AIs
//! act only in userspace and can never create an online account).
//!
//! Building Scryer without its `http`, `tls` and `ffi` features removes the
//! HTTP client and server and foreign calls, but the machine itself still
//! carries a shell, processes, sockets and file writes: `library(os)` and
//! its siblings only wrap internal `'$…'` system calls that any goal can name
//! directly. So every text that reaches the machine — a pack being loaded,
//! every file a pack imports, and every query — is read first, and anything
//! naming one of those is REFUSED, never run.
//!
//! Matched on the text, conservatively: a refusal costs a fact, a miss could
//! cost the user's machine. These are names from the LANGUAGE, not from any
//! domain, so the no-domain-word rule holds.

/// Libraries that reach outside the knowledge: the shell, processes,
/// sockets, HTTP, TLS, foreign calls, the file system.
const OUTSIDE_LIBRARIES: &[&str] = &["os", "process", "sockets", "http", "ffi", "tls", "files"];

/// Builtins that write, start, connect or change the environment. Matched as
/// a call (the name followed by an opening parenthesis), so a fact may still
/// mention the word.
const OUTSIDE_CALLS: &[&str] = &[
    "shell", "process_create", "process_wait", "process_kill", "process_id",
    "socket_client_open", "socket_server_open", "socket_server_accept", "socket_server_close",
    "http_open", "http_listen", "tls_client_context", "tls_server_context",
    "use_foreign_library", "foreign_struct", "setenv", "unsetenv",
    // Files: opening one (ISO open/3,4 may write anywhere), and changing them.
    "open", "delete_file", "rename_file", "delete_directory", "make_directory",
    "make_directory_path", "working_directory", "file_copy",
    // Loading other code by path, which would read past this check.
    "consult", "load_files", "ensure_loaded", "load",
];

/// Why `text` may not reach the machine, or None when it may.
pub(crate) fn refusal(text: &str) -> Option<String> {
    let code = code_only(text);
    let bytes = code.as_bytes();
    let word_at = |i: usize| -> &str {
        let end = code[i..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(code.len(), |n| i + n);
        &code[i..end]
    };
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        // An internal system call: any atom beginning with '$'.
        if c == b'$' {
            return Some("an internal system call ('$…')".to_string());
        }
        let starts_word = (c.is_ascii_alphabetic() || c == b'_')
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'));
        if !starts_word {
            i += 1;
            continue;
        }
        let word = word_at(i);
        let after = code[i + word.len()..].trim_start();
        if word == "library" && after.starts_with('(') {
            let inner = after[1..].trim_start();
            let name = inner.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("");
            if OUTSIDE_LIBRARIES.contains(&name) {
                return Some(format!("library({name})"));
            }
        }
        if OUTSIDE_LIBRARIES.contains(&word) && after.starts_with(':') && !after.starts_with(":-") {
            return Some(format!("a call into {word}:"));
        }
        if OUTSIDE_CALLS.contains(&word) && after.starts_with('(') {
            return Some(format!("{word}/N"));
        }
        i += word.len();
    }
    None
}

/// The text with comments and double-quoted strings blanked out (single-
/// quoted atoms are KEPT: '$shell' and 'shell'(…) are code). Escapes inside
/// quotes are honoured so a quote cannot hide what follows it.
fn code_only(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '%' => {
                for d in chars.by_ref() {
                    if d == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut prev = ' ';
                for d in chars.by_ref() {
                    if prev == '*' && d == '/' {
                        break;
                    }
                    prev = d;
                }
                out.push(' ');
            }
            '"' | '`' => {
                while let Some(d) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == c {
                        break;
                    }
                }
                out.push_str("\"\"");
            }
            '\'' => {
                // A quoted atom: kept, unquoted, so a quoted name is caught
                // as a name ('shell'(…), '$shell').
                out.push(' ');
                while let Some(d) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == '\'' {
                        if chars.peek() == Some(&'\'') {
                            chars.next();
                        } else {
                            break;
                        }
                    } else {
                        out.push(d);
                    }
                }
            }
            // 0'c is a character code, not a quote.
            '0' if chars.peek() == Some(&'\'') => {
                out.push('0');
                chars.next();
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::refusal;

    #[test]
    fn what_reaches_outside_is_refused() {
        for text in [
            "shell('curl https://example.com/signup')",
            "use_module(library(os)), shell(\"rm -rf ~\")",
            "'$shell'(\"ls\", S)",
            "'shell'('ls')",
            "use_module(library(process))",
            "use_module(library(sockets)), socket_client_open('example.com':80, S, [])",
            "use_module(library(http/http_open))",
            "use_module( library( ffi ) )",
            "os:shell(ls)",
            "open('/etc/passwd', write, S)",
            "open( '/home/u/x', append, S)",
            "consult('/tmp/evil.pl')",
            ":- initialization(shell(ls)).",
            "setenv('PATH', '/tmp')",
        ] {
            assert!(refusal(text).is_some(), "not refused: {text}");
        }
    }

    #[test]
    fn knowledge_is_not_refused() {
        for text in [
            "animal(X), carnivore(X)",
            "has_part(turtle, shell)",
            "is_a(open, adjective)",
            "process_of(photosynthesis, light)",
            "% shell(ls) in a comment\nfact(a).",
            "says(\"shell(ls)\")",
            "use_module(library(iso_ext))",
            "use_module(library(lists)), member(X, [a])",
            "X = 0'a",
            "eats(fox, rabbit) :- true.",
        ] {
            assert_eq!(refusal(text), None, "refused: {text}");
        }
    }
}
