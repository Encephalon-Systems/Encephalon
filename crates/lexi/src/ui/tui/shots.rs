//! Screenshots of the TUI for LOOKING at it, not for asserting on it.
//!
//!   LEXI_TUI_SHOTS=/some/dir cargo test --release -p lexi --bin lexi shots
//!   python3 crates/lexi/tools/render_shots.py /some/dir
//!
//! Drives a real `Session` through a short conversation, draws each scene into
//! ratatui's `TestBackend`, and writes every cell — symbol, colours, modifiers —
//! as JSON. `render_shots.py` turns those into PNGs on a dark and a light
//! terminal background, which is how a styling change can be judged without a
//! terminal at hand. Without the variable the test does nothing.

use std::fmt::Write as _;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;

use lexi::answer::Mind;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

use super::{draw_splash, App, Item, Status, LIGHT_THEME};
use crate::ui::session::Session;

fn colour(c: Color) -> String {
    match c {
        Color::Reset => "null".into(),
        Color::Rgb(r, g, b) => format!("\"#{r:02x}{g:02x}{b:02x}\""),
        // Named colours are not used by the theme; keep them visible if one
        // slips in, rather than silently drawing the default.
        other => format!("\"{other:?}\""),
    }
}

fn to_json(buf: &Buffer) -> String {
    let area = buf.area;
    let mut out = format!("{{\"w\":{},\"h\":{},\"cells\":[", area.width, area.height);
    for y in 0..area.height {
        out.push('[');
        for x in 0..area.width {
            let c = &buf[(x, y)];
            let sym = c.symbol().replace('\\', "\\\\").replace('"', "\\\"");
            let m = c.modifier;
            let _ = write!(
                out,
                "[\"{sym}\",{},{},{},{},{}]{}",
                colour(c.fg),
                colour(c.bg),
                u8::from(m.contains(Modifier::BOLD)),
                u8::from(m.contains(Modifier::ITALIC)),
                u8::from(m.contains(Modifier::DIM)),
                if x + 1 < area.width { "," } else { "" }
            );
        }
        out.push(']');
        if y + 1 < area.height {
            out.push(',');
        }
    }
    out.push_str("]}");
    out
}

/// Each scene in BOTH palettes: `<name>.dark.json` and `<name>.light.json`.
fn shoot(dir: &str, name: &str, w: u16, h: u16, mut draw: impl FnMut(&mut ratatui::Frame)) {
    for (theme, light) in [("dark", false), ("light", true)] {
        LIGHT_THEME.store(light, Ordering::Relaxed);
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(&mut draw).unwrap();
        std::fs::write(format!("{dir}/{name}.{theme}.json"), to_json(t.backend().buffer())).unwrap();
    }
    LIGHT_THEME.store(false, Ordering::Relaxed);
}

fn say(app: &mut App, session: &mut Session, text: &str) {
    app.items.push(Item::User(text.into()));
    let outcome = session.handle(text);
    app.refresh_counts(session);
    app.items.extend(outcome.entries.into_iter().map(Item::Entry));
}

#[test]
fn shots() {
    let Some(dir) = std::env::var_os("LEXI_TUI_SHOTS") else { return };
    let dir = dir.to_string_lossy().into_owned();
    std::fs::create_dir_all(&dir).unwrap();

    shoot(&dir, "0_splash", 100, 30, |f| draw_splash(f, 3, Duration::from_millis(1400)));

    let mut lexicon = Lexicon::new();
    lexicon.load_all();
    init_patterns(&mut lexicon);
    let validator = Validator::new(&lexicon);
    let store = format!("{dir}/shots.postcard");
    let mut session = Session::new(&lexicon, &validator, Mind::new(), store);
    let mut app = App::new(&session, Duration::from_millis(1400));

    shoot(&dir, "1_welcome", 100, 30, |f| app.draw(f));

    for turn in [
        "Hi there! My name is Maya and I love hiking.",
        "A gizmo is a dog.",
        "Is a gizmo an animal?",
        "Is a whale a fish?",
        "The dog ate the theorem.",
        "The cats is sleeping.",
        "Tom has 5 apples. He gives 2 to Ann. How many apples does Tom have?",
        ":know wolf",
    ] {
        say(&mut app, &mut session, turn);
    }
    app.status = Status::Ready;
    shoot(&dir, "2_conversation", 100, 34, |f| app.draw(f));

    app.insert(":");
    shoot(&dir, "3_palette", 100, 34, |f| app.draw(f));
    app.set_input("is a dolphin a mammal, and does it breathe air like we do?".into());
    app.status = Status::Thinking;
    shoot(&dir, "4_thinking", 100, 34, |f| app.draw(f));

    app.set_input(String::new());
    app.status = Status::Flash("saved".into(), Instant::now());
    say(&mut app, &mut session, ":help");
    app.scroll = 12;
    shoot(&dir, "5_scrolled", 100, 34, |f| app.draw(f));

    app.scroll = 0;
    app.status = Status::Ready;
    shoot(&dir, "6_narrow", 56, 26, |f| app.draw(f));
}
