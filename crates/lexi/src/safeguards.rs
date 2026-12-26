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
//! does the same (`aeterna_online_reply`, aeterna_care.pl).

/// The reply to a request to act online.
pub const DECLINED: &str = "I can't do that. I have no way onto the internet, and I never make accounts or act online for anyone. I work only here, on your computer, in our conversation and your files.";

/// Is this process running as root? Read from /proc, which is owned by the
/// process's effective user.
pub fn as_root() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map(|m| m.uid() == 0).unwrap_or(false)
}

/// Is `input` a request that Lexi act online (make an account, sign in, buy,
/// send, browse)? Asking HOW is not a request and is left to the other rules.
pub fn online_request(input: &str) -> bool {
    let lower = input.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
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
    "i need you to", "i would like you to", "go and", "go", "try to", "you should", "lexi",
];

fn online(w: &[&str]) -> bool {
    const ONE: &[&str] = &["register", "subscribe", "google", "browse", "download", "upload", "email", "tweet", "text"];
    const TWO: &[(&str, &str)] = &[
        ("sign", "up"), ("sign", "me"), ("sign", "in"), ("sign", "into"), ("log", "in"), ("log", "into"),
        ("log", "on"), ("log", "me"), ("login", "to"), ("go", "online"), ("get", "online"),
        ("search", "online"), ("search", "the"), ("look", "online"), ("post", "online"), ("post", "this"),
        ("post", "it"), ("send", "an"), ("send", "a"), ("send", "money"), ("send", "this"), ("send", "it"),
        ("send", "my"), ("connect", "to"), ("visit", "the"),
    ];
    const MAKE: &[&str] = &["create", "make", "open", "set", "start", "get"];
    const ACCOUNT: &[&str] = &["account", "accounts", "profile", "username", "password", "login", "address"];
    const TRADE: &[&str] = &["buy", "order", "purchase", "pay", "book", "rent", "sell", "bid"];
    match w {
        [] => false,
        [v, rest @ ..] => {
            ONE.contains(v)
                || rest.first().is_some_and(|n| TWO.contains(&(*v, *n)))
                || (MAKE.contains(v) && rest.iter().any(|r| ACCOUNT.contains(r)))
                || (TRADE.contains(v) && !rest.is_empty())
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
        ] {
            assert!(online_request(s), "not declined: {s}");
        }
    }

    #[test]
    fn talk_about_it_is_not() {
        for s in [
            "How do I create an account?", "I bought a new phone.", "My account is empty.",
            "I signed up for a class.", "Make me a sandwich.", "Open the door.", "What is an email?",
        ] {
            assert!(!online_request(s), "declined: {s}");
        }
    }
}
