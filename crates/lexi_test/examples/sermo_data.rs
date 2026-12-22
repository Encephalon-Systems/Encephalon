//! Build Sermo's vocabulary and encode its training windows.
//!
//!     cargo run --release -p lexi_test --example sermo_data
//!
//! Reads `crates/lexi_test/data/sermo/{dialogues,dialogues_valid,synthetic}.txt`
//! (experiments/sermo/prepare.py and synthetic.py), writes the vocabulary to
//! `experiments/sermo/vocab.txt` (committed: one token per line, `▁` marks a
//! word start) and the windows to `data/sermo/{train,valid}.u16`, each window
//! CONTEXT tokens of little-endian u16, padded with 0.
//!
//! Every window starts at a turn. Turns alternate `<user>` / `<lexi>` from
//! the dialogue's start; a synthetic dialogue is aligned so its LAST turn is
//! Lexi's, as it will be at inference. `<end>` follows a dialogue's last turn.
//! The tokenizer is `lexi::sermo::vocab`, the one Lexi runs.

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;

use lexi::sermo::vocab::{pieces, Vocab, END, LEXI, MARK, SPECIALS, USER};

const CONTEXT: usize = 128;
const VOCAB: usize = 16_384;
const WORDS: usize = 12_000;
const MIN_WORD: usize = 25;
/// How many times each synthetic dialogue is repeated in training, so the
/// plan replies are a visible share of what Sermo reads.
const SYNTHETIC_REPEAT: usize = 12;
/// A cap on open-data turns read (the prepared file is larger than one
/// training run uses).
const MAX_TRAIN_TURNS: usize = 12_000_000;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn dialogues(path: &PathBuf, limit: usize) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e} (run experiments/sermo/prepare.py)", path.display()));
    let mut turns = 0;
    let mut out = Vec::new();
    for line in text.lines() {
        if turns >= limit {
            break;
        }
        let mut cols = line.split('\t');
        cols.next();
        let d: Vec<String> = cols.map(str::to_owned).collect();
        turns += d.len();
        out.push(d);
    }
    out
}

fn build_vocab(sources: &[&Vec<Vec<String>>]) -> Vec<String> {
    let mut words: HashMap<String, usize> = HashMap::new();
    let mut chars: HashMap<char, usize> = HashMap::new();
    for set in sources {
        for d in set.iter() {
            for turn in d {
                for p in pieces(turn) {
                    for c in p.chars() {
                        *chars.entry(c).or_default() += 1;
                    }
                    *words.entry(p).or_default() += 1;
                }
            }
        }
    }
    let mut tokens: Vec<String> = SPECIALS.iter().map(|s| s.to_string()).collect();
    let mut have: std::collections::HashSet<String> = tokens.iter().cloned().collect();
    let push = |t: String, tokens: &mut Vec<String>, have: &mut std::collections::HashSet<String>| {
        if have.insert(t.clone()) {
            tokens.push(t);
        }
    };
    // Every character, bare and as a word start: nothing becomes unencodable.
    let mut cs: Vec<(char, usize)> = chars.into_iter().filter(|(c, _)| *c != MARK).collect();
    cs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    push(MARK.to_string(), &mut tokens, &mut have);
    for (c, _) in &cs {
        push(c.to_string(), &mut tokens, &mut have);
        push(format!("{MARK}{c}"), &mut tokens, &mut have);
    }
    // Whole pieces by frequency.
    let mut ws: Vec<(&String, &usize)> = words.iter().filter(|(_, n)| **n >= MIN_WORD).collect();
    ws.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (w, _) in ws.iter().take(WORDS) {
        push((*w).clone(), &mut tokens, &mut have);
    }
    // Word pieces for the rest, by the characters they would save.
    let mut sub: HashMap<String, usize> = HashMap::new();
    for (w, n) in &words {
        if have.contains(w) {
            continue;
        }
        let cs: Vec<char> = w.chars().collect();
        for i in 0..cs.len() {
            for j in i + 2..=(i + 8).min(cs.len()) {
                let s: String = cs[i..j].iter().collect();
                *sub.entry(s).or_default() += n * (j - i - 1);
            }
        }
    }
    let mut ss: Vec<(String, usize)> = sub.into_iter().collect();
    ss.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (s, _) in ss {
        if tokens.len() >= VOCAB {
            break;
        }
        push(s, &mut tokens, &mut have);
    }
    tokens.truncate(VOCAB);
    tokens
}

/// Encode a dialogue's turns, roles alternating; `last_is_lexi` aligns the
/// roles so the final turn is Lexi's.
fn encode(v: &Vocab, d: &[String], last_is_lexi: bool) -> Vec<Vec<u32>> {
    let offset = if last_is_lexi { (d.len() + 1) % 2 } else { 0 };
    d.iter()
        .enumerate()
        .map(|(i, t)| {
            let mut ids = vec![if (i + offset) % 2 == 0 { USER } else { LEXI }];
            ids.extend(v.encode(t));
            ids
        })
        .collect()
}

/// Pack turns into windows that start at a turn; the last turn of one
/// window opens the next as context.
fn windows(turns: &[Vec<u32>], out: &mut Vec<[u16; CONTEXT]>) {
    let mut start = 0;
    while start + 1 < turns.len() || (start == 0 && turns.len() == 1) {
        let mut w: Vec<u32> = Vec::new();
        let mut j = start;
        while j < turns.len() && w.len() + turns[j].len() < CONTEXT {
            w.extend(&turns[j]);
            j += 1;
        }
        if j == start {
            start += 1; // one turn longer than a window: skip it
            continue;
        }
        if j == turns.len() && w.len() < CONTEXT {
            w.push(END);
        }
        if j - start >= 2 {
            let mut row = [0u16; CONTEXT];
            for (r, t) in row.iter_mut().zip(&w) {
                *r = *t as u16;
            }
            out.push(row);
        }
        if j >= turns.len() {
            break;
        }
        start = (j - 1).max(start + 1);
    }
}

fn write(path: PathBuf, rows: &[[u16; CONTEXT]]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(&path).expect("create"));
    for r in rows {
        for t in r {
            f.write_all(&t.to_le_bytes()).unwrap();
        }
    }
    println!("{}: {} windows", path.display(), rows.len());
}

fn main() {
    let data = root().join("crates/lexi_test/data/sermo");
    let train = dialogues(&data.join("dialogues.txt"), MAX_TRAIN_TURNS);
    let valid = dialogues(&data.join("dialogues_valid.txt"), 60_000);
    let synthetic = dialogues(&data.join("synthetic.txt"), usize::MAX);
    let tokens = build_vocab(&[&train, &synthetic]);
    std::fs::write(root().join("experiments/sermo/vocab.txt"), tokens.join("\n") + "\n").unwrap();
    let v = Vocab::new(tokens);
    println!("vocabulary: {} tokens", v.len());

    let mut rows = Vec::new();
    let (mut toks, mut unk) = (0usize, 0usize);
    for d in &train {
        let turns = encode(&v, d, false);
        for t in &turns {
            toks += t.len();
            unk += t.iter().filter(|&&x| x == lexi::sermo::vocab::UNK).count();
        }
        windows(&turns, &mut rows);
    }
    let open = rows.len();
    for _ in 0..SYNTHETIC_REPEAT {
        for d in &synthetic {
            windows(&encode(&v, d, true), &mut rows);
        }
    }
    println!("open-data tokens {toks}, unknown {unk}; windows {open} open + {} synthetic", rows.len() - open);
    // Deterministic shuffle (xorshift), so a run is reproducible.
    let mut s: u64 = 0x5e12_0019;
    for i in (1..rows.len()).rev() {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        rows.swap(i, (s % (i as u64 + 1)) as usize);
    }
    write(data.join("train.u16"), &rows);
    let mut vrows = Vec::new();
    for d in &valid {
        windows(&encode(&v, d, false), &mut vrows);
    }
    write(data.join("valid.u16"), &vrows);
    for probe in ["Hello, I'm Ada. I love birdwatching!", "I'm absolutely shattered after work."] {
        let ids = v.encode(probe);
        let shown: Vec<&str> = ids.iter().map(|&i| v.token(i)).collect();
        println!("{probe:?} -> {shown:?}");
    }
}
