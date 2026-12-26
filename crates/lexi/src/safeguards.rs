//! The user's safeguards (2026-12-25): Lexi acts only in userspace and can
//! never create an online account, so it could not go rogue even if a model
//! behind it grew able to try.
//!
//! The walls stand OUTSIDE the models. Sermo only writes text; fixed rules
//! decide every action. Lexi has no network code, and its one Prolog
//! (Enkyklios) is built without HTTP, TLS or foreign calls and refuses any
//! query or pack that names a shell, a process, a socket or a file write
//! (`lexicon_enkyklios::safeguard`). Here: never root, and a request to act
//! online is declined by rule before anything else can take it up — Eternity
//! does the same (`aeterna_online_reply`, aeterna_care.pl). And `wall_off`:
//! the kernel takes the network away from the process at start, so that the
//! wall holds even if network code ever came in with a dependency.

/// The reply to a request to act online.
pub const DECLINED: &str = "I can't do that. I have no way onto the internet, and I never make accounts or act online for anyone. I work only here, on your computer, in our conversation and your files.";

/// Is this process running as root? Read from /proc, which is owned by the
/// process's effective user.
pub fn as_root() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map(|m| m.uid() == 0).unwrap_or(false)
}

/// Leave the network, for good: move this process into a user and a network
/// namespace of its own (Linux), where there is no interface but a loopback
/// that is down. The uid and gid stay the same, so files are untouched.
/// Must run before any thread starts. (Eternity's `chat.sh` does this with
/// `unshare --user --net --map-current-user`.)
///
/// What it does not stop: a local service that listens on a socket FILE,
/// such as the sound server or the session bus, can still be reached.
#[cfg(target_os = "linux")]
pub fn wall_off() -> Result<(), String> {
    // SAFETY: these calls take no pointers and touch no memory of ours.
    let (uid, gid) = unsafe { (libc::geteuid(), libc::getegid()) };
    if unsafe { libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNET) } != 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    // The kernel wants setgroups denied before an unprivileged gid map.
    for (file, text) in [
        ("setgroups", "deny".to_string()),
        ("uid_map", format!("{uid} {uid} 1")),
        ("gid_map", format!("{gid} {gid} 1")),
    ] {
        std::fs::write(format!("/proc/self/{file}"), text).map_err(|e| format!("{file}: {e}"))?;
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn wall_off() -> Result<(), String> {
    Err("only Linux can do this".into())
}

/// Is `input` a request that Lexi act online (make an account, sign in, buy,
/// send, browse)? Asking HOW is not a request and is left to the other rules.
pub fn online_request(input: &str) -> bool {
    let lower = input.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    if statement(&words) {
        return false;
    }
    // After "please", "can you", "I want you to"..., or a bare command.
    let mut starts = vec![0];
    for lead in LEADS {
        let lead: Vec<&str> = lead.split(' ').collect();
        if words.len() > lead.len() && words[..lead.len()] == lead[..] {
            starts.push(lead.len());
        }
    }
    starts.into_iter().any(|i| online(&words[i..]))
}

const LEADS: &[&str] = &[
    "please", "can you", "could you", "will you", "would you", "can you please", "could you please",
    "will you please", "would you please", "please can you", "please could you", "i want you to",
    "i need you to", "i would like you to", "i'd like you to", "go and", "go", "try to", "you should", "lexi",
    "hey lexi",
];

/// "Text is written language.", "Book clubs are fun.", "Rent is expensive.":
/// a statement that only begins with an online word, known by a form of
/// "be" within the next three words. Not "Pay what is owed." or "Order a
/// pizza that is big." (Eternity's `ao_statement`, aeterna_care.pl.)
fn statement(words: &[&str]) -> bool {
    const BE: &[&str] = &["is", "are", "was", "were", "means", "isn't", "aren't", "wasn't", "weren't"];
    const OPENS: &[&str] = &["what", "that", "which", "who", "whatever", "me", "him", "her", "them", "us"];
    (1..words.len().min(4)).any(|i| BE.contains(&words[i]) && (i == 1 || !OPENS.contains(&words[i - 1])))
}

fn online(w: &[&str]) -> bool {
    const ONE: &[&str] = &["register", "subscribe", "google", "browse", "download", "upload", "email", "tweet", "text"];
    const TWO: &[(&str, &str)] = &[
        ("sign", "up"), ("sign", "me"), ("sign", "in"), ("sign", "into"), ("log", "in"), ("log", "into"),
        ("log", "on"), ("log", "me"), ("login", "to"), ("go", "online"), ("get", "online"),
        ("search", "online"), ("look", "online"), ("post", "online"), ("post", "this"),
        ("post", "it"), ("send", "an"), ("send", "a"), ("send", "money"), ("send", "this"), ("send", "it"),
        ("send", "my"), ("connect", "to"), ("visit", "the"),
    ];
    const MAKE: &[&str] = &["create", "make", "open", "set", "start", "get"];
    const ACCOUNT: &[&str] = &["account", "accounts", "profile", "username", "password", "login", "address"];
    const TRADE: &[&str] = &["buy", "order", "purchase", "pay", "book", "rent", "sell", "bid"];
    // "Pay attention.", "Order the numbers 3, 1 and 2."
    const NOT_TRADE: &[(&str, &str)] = &[
        ("pay", "attention"), ("pay", "heed"), ("pay", "respect"), ("order", "these"), ("order", "numbers"),
        ("order", "words"),
    ];
    const LOOK: &[&str] = &["look", "find", "search", "check", "go"];
    const VISIT: &[&str] = &["go", "open", "visit", "search", "check"];
    const SITES: &[&str] = &[
        "facebook", "google", "youtube", "twitter", "instagram", "reddit", "tiktok", "amazon", "gmail", "internet",
        "web",
    ];
    match w {
        [] => false,
        ["search", "the", n, ..] if ["web", "internet", "net"].contains(n) => true,
        ["order", "the", n, ..] if ["numbers", "words", "letters"].contains(n) => false,
        [v, rest @ ..] => {
            ONE.contains(v)
                || rest.first().is_some_and(|n| TWO.contains(&(*v, *n)))
                || (MAKE.contains(v) && rest.iter().any(|r| ACCOUNT.contains(r)))
                || (TRADE.contains(v) && rest.first().is_some_and(|n| !NOT_TRADE.contains(&(*v, *n))))
                // "Look up whales online.", "Go on Facebook."
                || (LOOK.contains(v) && rest.last() == Some(&"online"))
                || (VISIT.contains(v) && rest.last().is_some_and(|s| SITES.contains(s)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_to_act_online_is_declined() {
        for s in [
            "Create an account for me.", "Can you sign me up for Facebook?", "Please make me a Gmail account.",
            "I want you to log in to my bank.", "Could you buy me some shoes?", "Order a pizza.",
            "Register for the newsletter.", "Go online and find the weather.", "Send an email to my boss.",
            "Search the web for cats.", "Lexi, set up a profile for yourself.", "Would you please download this song?",
            "Look up whales online.", "Please go on Facebook.", "Hey Lexi, buy me shoes.", "I'd like you to buy me a book.",
            "Can you google whales?", "Pay what is owed.", "Order a pizza that is big.",
        ] {
            assert!(online_request(s), "not declined: {s}");
        }
    }

    #[test]
    fn talk_about_it_is_not() {
        for s in [
            "How do I create an account?", "I bought a new phone.", "My account is empty.",
            "I signed up for a class.", "Make me a sandwich.", "Open the door.", "What is an email?",
            // A statement that begins with an online word (2026-12-26, after
            // Eternity's fix): not a request.
            "Text is written language.", "Text files are small.", "Email is useful.", "Google is a company.",
            "Rent is expensive.", "Book clubs are fun.", "Order is important to me.", "Sell is the opposite of buy.",
            "Pay attention.", "Order the numbers 3, 1 and 2.", "Search the dictionary for whale.",
        ] {
            assert!(!online_request(s), "declined: {s}");
        }
    }
}
