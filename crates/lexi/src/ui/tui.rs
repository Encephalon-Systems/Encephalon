//! The full-screen front end.
//!
//!   ✦ lexi  grammar · memory · reasoning          lexi_memory.postcard · 3 facts
//!   ▌ ✦ lexi 0.3.0                                  ← welcome, scrolls away
//!   › is a dog a mammal?                            ← you
//!   ◆ Yes — dog is a mammal.                        ← Lexi
//!     │ props: …                                    ← a :command's detail view
//!   ╭ you ─────────────────────────────────────╮
//!   │ › _                                       │   ← `:` opens the command list
//!   ╰──────────────────────────────── ⏎ send ──╯
//!   enter send · tab complete · ↑↓ history …       ● ready
//!
//! Two things it does that are not decoration:
//!
//! - **Stray output is silenced.** The engine prints its load progress to
//!   stdout, and anything printed while a full-screen UI is up lands in the
//!   middle of it. On unix the TUI draws to a DUPLICATE of the terminal's fd
//!   and points fds 1 and 2 at /dev/null for the session, restoring them on
//!   exit and in the panic hook (so a panic message is still seen).
//! - **The lexicon loads on a worker thread** behind a splash, since it takes
//!   seconds and a frozen black screen reads as a hang.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};
use ratatui::{Frame, Terminal, TerminalOptions, Viewport};
use unicode_width::UnicodeWidthChar;

use lexi::answer::Mind;
use lexicon_grammaticae::patterns::init_patterns;
use lexicon_grammaticae::validator::Validator;
use lexicon_grammaticae::Lexicon;

use super::out::{Entry, Tone};
use super::plain;
use super::session::{SaveState, Session, COMMANDS};
use super::wrap::wrap;

// ---------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------

/// The colours, by ROLE. The theme hard-codes RGB, so it must be chosen for
/// the terminal's background: a grey that is quiet on black is invisible on
/// white. `LEXI_THEME=light|dark` decides; otherwise `COLORFGBG` (set by many
/// terminals) is read, and dark is the default.
struct Palette {
    violet: Color,
    /// Borders and gutters: the input box, the command list, a detail view's `│`.
    line: Color,
    green: Color,
    teal: Color,
    amber: Color,
    rose: Color,
    dim: Color,
    faint: Color,
    /// Text on a violet badge.
    ink: Color,
    selected: Color,
}

const DARK: Palette = Palette {
    violet: Color::Rgb(180, 142, 240),
    line: Color::Rgb(70, 160, 175),
    green: Color::Rgb(72, 200, 120),
    teal: Color::Rgb(110, 200, 210),
    amber: Color::Rgb(230, 180, 90),
    rose: Color::Rgb(235, 110, 120),
    dim: Color::Rgb(190, 190, 205),
    faint: Color::Rgb(145, 145, 162),
    ink: Color::Rgb(22, 20, 30),
    selected: Color::Rgb(48, 42, 66),
};

const LIGHT: Palette = Palette {
    violet: Color::Rgb(112, 64, 196),
    line: Color::Rgb(40, 128, 142),
    green: Color::Rgb(10, 125, 60),
    teal: Color::Rgb(14, 116, 130),
    amber: Color::Rgb(166, 98, 0),
    rose: Color::Rgb(190, 40, 60),
    dim: Color::Rgb(88, 88, 104),
    faint: Color::Rgb(128, 128, 142),
    ink: Color::Rgb(255, 255, 255),
    selected: Color::Rgb(230, 222, 246),
};

static LIGHT_THEME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn pal() -> &'static Palette {
    if LIGHT_THEME.load(std::sync::atomic::Ordering::Relaxed) {
        &LIGHT
    } else {
        &DARK
    }
}

/// Whether the terminal has a light background, from the environment.
fn light_background(theme: Option<&str>, colorfgbg: Option<&str>) -> bool {
    match theme.map(str::to_ascii_lowercase).as_deref() {
        Some("light") => return true,
        Some("dark") => return false,
        _ => {}
    }
    // "fg;bg" or "fg;default;bg": the LAST field is the background's ANSI
    // index, and 7 / 15 are the two whites.
    colorfgbg
        .and_then(|v| v.rsplit(';').next())
        .and_then(|bg| bg.trim().parse::<u8>().ok())
        .is_some_and(|bg| matches!(bg, 7 | 15))
}

fn fg(c: Color) -> Style {
    Style::new().fg(c)
}

fn tone(t: Tone) -> Style {
    match t {
        Tone::Plain => Style::new(),
        Tone::Dim => fg(pal().dim),
        Tone::Bold => Style::new().add_modifier(Modifier::BOLD),
        Tone::Accent => fg(pal().teal),
        Tone::Heading => fg(pal().violet).add_modifier(Modifier::BOLD),
        Tone::Good => fg(pal().green),
        Tone::Warn => fg(pal().amber),
        Tone::Bad => fg(pal().rose),
        Tone::Symbol => fg(pal().green).add_modifier(Modifier::BOLD),
    }
}

const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Commands only the TUI knows: they act on the screen, not the conversation.
const SCREEN_COMMANDS: &[(&str, &str, &str)] = &[(":clear", "", "clear screen and input history (memory is kept)")];

type Term = Terminal<CrosstermBackend<Box<dyn Write>>>;

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn run(store: String) {
    LIGHT_THEME.store(
        light_background(
            std::env::var("LEXI_THEME").ok().as_deref(),
            std::env::var("COLORFGBG").ok().as_deref(),
        ),
        std::sync::atomic::Ordering::Relaxed,
    );
    let (writer, quiet) = terminal_writer();
    let mut terminal = match setup(writer) {
        Ok(t) => t,
        Err(e) => {
            let _ = disable_raw_mode();
            let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture, DisableBracketedPaste, Show);
            quiet.end();
            eprintln!("Could not start the terminal UI ({e}); run with --plain.");
            std::process::exit(1);
        }
    };
    // Only NOW silence fds 1 and 2: setting the terminal up asks it for the
    // cursor position, and crossterm writes that query to stdout itself — sent
    // to /dev/null, it is never answered and startup times out.
    quiet.mute();
    install_panic_hook();

    // The lexicon loads on a worker so the splash can animate.
    let loader = std::thread::Builder::new()
        .name("lexicon-load".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let mut lexicon = Lexicon::new();
            lexicon.load_all();
            init_patterns(&mut lexicon);
            lexicon
        })
        .expect("spawn the lexicon loader");
    let started = Instant::now();
    let mut frame = 0usize;
    while !loader.is_finished() {
        let _ = terminal.draw(|f| draw_splash(f, frame, started.elapsed()));
        frame += 1;
        if let Ok(true) = event::poll(Duration::from_millis(80)) {
            match event::read() {
                Ok(Event::Key(k))
                    if k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c' | 'd')) =>
                {
                    teardown(&mut terminal, &quiet);
                    std::process::exit(130);
                }
                Ok(Event::Resize(w, h)) => {
                    let _ = terminal.resize(Rect::new(0, 0, w, h));
                }
                _ => {}
            }
        }
    }
    let lexicon = loader.join().expect("the lexicon loader panicked");
    let load_time = started.elapsed();
    let validator = Validator::new(&lexicon);

    // A missing store starts empty. Never overwrite an unreadable save on exit.
    let mind = match Mind::load(&store) {
        Ok(m) => m,
        Err(e) => {
            teardown(&mut terminal, &quiet);
            eprintln!("Could not read {store}: {e}. Choose another memory file to start fresh.");
            std::process::exit(1);
        }
    };
    let mut session = Session::new(&lexicon, &validator, mind, store.clone());
    let mut app = App::new(&session, load_time);

    let result = app.run(&mut terminal, &mut session);

    let goodbye = session.finish();
    teardown(&mut terminal, &quiet);
    if let Err(e) = result {
        eprintln!("terminal error: {e}");
    }
    // Leave a trace in the ordinary scrollback: the alternate screen is gone.
    for entry in app.exit_entries.iter().chain(goodbye.iter()) {
        plain::print_entry(entry);
    }
}

/// A FIXED viewport the size of the screen, resized by hand on
/// `Event::Resize`. Not `Terminal::new`: its fullscreen viewport asks the
/// terminal for the cursor position at start-up (crossterm writes that query
/// to stdout itself), which some terminals answer slowly or never — and a
/// fullscreen UI has no use for the answer.
fn setup(writer: Box<dyn Write>) -> io::Result<Term> {
    enable_raw_mode()?;
    let (w, h) = ratatui::crossterm::terminal::size()?;
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(writer),
        TerminalOptions { viewport: Viewport::Fixed(Rect::new(0, 0, w, h)) },
    )?;
    // No `terminal.clear()`: it saves and restores the cursor around the
    // clear, which is the same cursor-position query. A fresh alternate screen
    // is already blank, and the first draw paints every cell.
    execute!(terminal.backend_mut(), EnterAlternateScreen, EnableMouseCapture, EnableBracketedPaste)?;
    Ok(terminal)
}

fn teardown(terminal: &mut Term, quiet: &Quiet) {
    let _ = disable_raw_mode();
    let _ = execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableBracketedPaste,
        Show
    );
    let _ = terminal.backend_mut().flush();
    quiet.end();
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        restore_fds();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture, DisableBracketedPaste, Show);
        previous(info);
    }));
}

// ---------------------------------------------------------------------------
// Stray-output silencing (unix)
// ---------------------------------------------------------------------------

#[cfg(unix)]
mod fds {
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::sync::atomic::{AtomicI32, Ordering};

    pub static SAVED_OUT: AtomicI32 = AtomicI32::new(-1);
    pub static SAVED_ERR: AtomicI32 = AtomicI32::new(-1);

    /// A duplicate of stdout to draw on, with 1 and 2 saved for `restore`.
    /// Nothing is silenced yet — that is `mute`, once the terminal is set up.
    pub fn prepare() -> Option<std::fs::File> {
        // SAFETY: plain fd syscalls on descriptors this process owns; every
        // result is checked before use.
        unsafe {
            let draw = libc::dup(1);
            let out = libc::dup(1);
            let err = libc::dup(2);
            if draw < 0 || out < 0 || err < 0 {
                return None;
            }
            SAVED_OUT.store(out, Ordering::SeqCst);
            SAVED_ERR.store(err, Ordering::SeqCst);
            Some(std::fs::File::from_raw_fd(draw))
        }
    }

    /// Point fds 1 and 2 at /dev/null.
    pub fn mute() {
        let _ = std::io::Write::flush(&mut std::io::stdout());
        if SAVED_OUT.load(Ordering::SeqCst) < 0 {
            return;
        }
        if let Ok(null) = std::fs::OpenOptions::new().write(true).open("/dev/null") {
            // SAFETY: redirecting this process's own stdout/stderr.
            unsafe {
                libc::dup2(null.as_raw_fd(), 1);
                libc::dup2(null.as_raw_fd(), 2);
            }
        }
    }

    pub fn restore() {
        let _ = std::io::Write::flush(&mut std::io::stdout());
        let out = SAVED_OUT.swap(-1, Ordering::SeqCst);
        let err = SAVED_ERR.swap(-1, Ordering::SeqCst);
        // SAFETY: restoring descriptors saved by `silence`.
        unsafe {
            if out >= 0 {
                libc::dup2(out, 1);
                libc::close(out);
            }
            if err >= 0 {
                libc::dup2(err, 2);
                libc::close(err);
            }
        }
    }
}

struct Quiet;

impl Quiet {
    fn mute(&self) {
        #[cfg(unix)]
        fds::mute();
    }

    fn end(&self) {
        restore_fds();
    }
}

fn restore_fds() {
    #[cfg(unix)]
    fds::restore();
}

fn terminal_writer() -> (Box<dyn Write>, Quiet) {
    #[cfg(unix)]
    if let Some(file) = fds::prepare() {
        return (Box::new(file) as Box<dyn Write>, Quiet);
    }
    (Box::new(io::stdout()), Quiet)
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

enum Item {
    Welcome,
    User(String),
    Entry(Entry),
}

enum Status {
    Ready,
    Thinking,
    Flash(String, Instant),
    SaveFailed,
}

enum Action {
    Submit(String),
    Quit,
}

struct App {
    items: Vec<Item>,
    input: String,
    /// Cursor position in CHARS, not bytes.
    cursor: usize,
    history: Vec<String>,
    history_pos: Option<usize>,
    draft: String,
    /// Lines scrolled up from the bottom; 0 follows the conversation.
    scroll: usize,
    view_height: usize,
    palette_sel: usize,
    palette_dismissed: bool,
    /// When the command list's ticker cycle began: reset on every key, so a
    /// newly selected row starts from its beginning.
    ticker_epoch: Instant,
    /// Whether the last drawn command list cut any row short — the only
    /// time the loop needs to wake up on its own to scroll it.
    palette_overflow: std::cell::Cell<bool>,
    status: Status,
    store_name: String,
    facts: usize,
    events: usize,
    exit_entries: Vec<Entry>,
}

impl App {
    fn new(session: &Session, load_time: Duration) -> Self {
        let mut app = App::blank(&session.store);
        app.items.extend(session.greeting().into_iter().map(Item::Entry));
        app.status = Status::Flash(format!("loaded in {:.1}s", load_time.as_secs_f32()), Instant::now());
        app.refresh_counts(session);
        app
    }

    /// An app with no conversation yet — what `new` starts from, and what the
    /// rendering tests draw without loading a lexicon.
    fn blank(store: &str) -> Self {
        let store_name = std::path::Path::new(store)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| store.to_string());
        App {
            items: vec![Item::Welcome],
            input: String::new(),
            cursor: 0,
            history: Vec::new(),
            history_pos: None,
            draft: String::new(),
            scroll: 0,
            view_height: 10,
            palette_sel: 0,
            palette_dismissed: false,
            ticker_epoch: Instant::now(),
            palette_overflow: std::cell::Cell::new(false),
            status: Status::Ready,
            store_name,
            facts: 0,
            events: 0,
            exit_entries: Vec::new(),
        }
    }

    fn refresh_counts(&mut self, session: &Session) {
        self.facts = session.mind.memory().len();
        self.events = session.mind.memory().event_count();
    }

    fn run(&mut self, terminal: &mut Term, session: &mut Session) -> io::Result<()> {
        loop {
            self.palette_overflow.set(false);
            terminal.draw(|f| self.draw(f))?;
            // The steady display has no animation. Block in read until an
            // event arrives, with a deadline only for transient messages —
            // and, while the command list cuts a row short, for its ticker.
            let flash = match self.status {
                Status::Flash(_, at) => Some(Duration::from_secs(4).saturating_sub(at.elapsed())),
                _ => None,
            };
            let ticker = self.palette_overflow.get().then_some(TICKER_STEP);
            if let Some(wait) = [flash, ticker].into_iter().flatten().min() {
                if wait.is_zero() || !event::poll(wait)? {
                    if flash.is_some_and(|f| f <= wait) {
                        self.status = Status::Ready;
                    }
                    continue;
                }
            }
            let action = match event::read()? {
                Event::Key(k) if k.kind != KeyEventKind::Release => {
                    self.ticker_epoch = Instant::now();
                    self.on_key(k)
                }
                Event::Mouse(m) => {
                    match m.kind {
                        MouseEventKind::ScrollUp => self.scroll = self.scroll.saturating_add(3),
                        MouseEventKind::ScrollDown => self.scroll = self.scroll.saturating_sub(3),
                        _ => {}
                    }
                    None
                }
                Event::Resize(w, h) => {
                    terminal.resize(Rect::new(0, 0, w, h))?;
                    None
                }
                Event::Paste(text) => {
                    self.insert(&text.replace("\r\n", " ").replace(['\r', '\n'], " "));
                    None
                }
                _ => None,
            };
            match action {
                Some(Action::Quit) => return Ok(()),
                Some(Action::Submit(text)) => {
                    if self.submit(terminal, session, text)? {
                        return Ok(());
                    }
                }
                None => {}
            }
        }
    }

    /// Run one turn. Returns true when the conversation is over.
    fn submit(&mut self, terminal: &mut Term, session: &mut Session, text: String) -> io::Result<bool> {
        let screen_only = text.eq_ignore_ascii_case(":clear");
        if screen_only || text.trim_end_matches(['.', '!', '?']).eq_ignore_ascii_case("clear this conversation") {
            self.clear_screen();
        }
        if screen_only {
            self.status = Status::Flash("cleared".into(), Instant::now());
            return Ok(false);
        }
        self.items.push(Item::User(text.clone()));
        self.scroll = 0;
        self.status = Status::Thinking;
        // Answering is synchronous; draw first so the turn and the thinking
        // marker are on screen while it runs.
        terminal.draw(|f| self.draw(f))?;

        let outcome = session.handle(&text);
        self.refresh_counts(session);
        if outcome.quit {
            self.exit_entries = outcome.entries;
            return Ok(true);
        }
        self.items.extend(outcome.entries.into_iter().map(Item::Entry));
        self.status = match outcome.save {
            SaveState::Saved => Status::Flash("saved".into(), Instant::now()),
            SaveState::Failed => Status::SaveFailed,
            SaveState::NotRequested => Status::Ready,
        };
        Ok(false)
    }

    fn clear_screen(&mut self) {
        self.items = vec![Item::Welcome];
        self.scroll = 0;
        self.history.clear();
        self.history_pos = None;
        self.draft.clear();
        self.set_input(String::new());
    }

    // -- input ---------------------------------------------------------------

    fn byte_at(&self, char_idx: usize) -> usize {
        self.input.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(self.input.len())
    }

    fn char_len(&self) -> usize {
        self.input.chars().count()
    }

    fn set_input(&mut self, text: String) {
        self.input = text;
        self.cursor = self.char_len();
        self.palette_sel = 0;
        self.palette_dismissed = false;
    }

    fn insert(&mut self, text: &str) {
        let at = self.byte_at(self.cursor);
        self.input.insert_str(at, text);
        self.cursor += text.chars().count();
        self.palette_sel = 0;
        self.palette_dismissed = false;
        self.history_pos = None;
    }

    fn delete_range(&mut self, from: usize, to: usize) {
        let (a, b) = (self.byte_at(from), self.byte_at(to));
        self.input.replace_range(a..b, "");
        self.cursor = from;
        self.palette_sel = 0;
        self.palette_dismissed = false;
    }

    fn word_start_before(&self, from: usize) -> usize {
        let chars: Vec<char> = self.input.chars().collect();
        let mut i = from;
        while i > 0 && chars[i - 1].is_whitespace() {
            i -= 1;
        }
        while i > 0 && !chars[i - 1].is_whitespace() {
            i -= 1;
        }
        i
    }

    fn word_end_after(&self, from: usize) -> usize {
        let chars: Vec<char> = self.input.chars().collect();
        let mut i = from;
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    fn history_step(&mut self, back: bool) {
        if self.history.is_empty() {
            return;
        }
        let pos = match (self.history_pos, back) {
            (None, true) => {
                self.draft = self.input.clone();
                Some(self.history.len() - 1)
            }
            (None, false) => return,
            (Some(p), true) => Some(p.saturating_sub(1)),
            (Some(p), false) if p + 1 < self.history.len() => Some(p + 1),
            (Some(_), false) => None,
        };
        let text = match pos {
            Some(p) => self.history[p].clone(),
            None => std::mem::take(&mut self.draft),
        };
        self.set_input(text);
        self.history_pos = pos;
        // Recalling a command should not pop the list open over it.
        self.palette_dismissed = true;
    }

    /// The commands matching what is typed, when the input is a bare `:word`.
    fn palette(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        if self.palette_dismissed || !self.input.starts_with(':') || self.input.contains(char::is_whitespace) {
            return Vec::new();
        }
        let typed = self.input.to_lowercase();
        COMMANDS
            .iter()
            .chain(SCREEN_COMMANDS.iter())
            .filter(|(name, _, _)| name.starts_with(typed.as_str()))
            .copied()
            .collect()
    }

    fn on_key(&mut self, k: KeyEvent) -> Option<Action> {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        let palette = self.palette();
        let sel = self.palette_sel.min(palette.len().saturating_sub(1));

        match k.code {
            KeyCode::Char('c') if ctrl => {
                if self.input.is_empty() {
                    return Some(Action::Quit);
                }
                self.set_input(String::new());
            }
            KeyCode::Char('d') if ctrl => {
                if self.input.is_empty() {
                    return Some(Action::Quit);
                }
                if self.cursor < self.char_len() {
                    self.delete_range(self.cursor, self.cursor + 1);
                }
            }
            KeyCode::Char('l') if ctrl => return Some(Action::Submit(":clear".into())),
            KeyCode::Char('a') if ctrl => self.cursor = 0,
            KeyCode::Char('e') if ctrl => self.cursor = self.char_len(),
            KeyCode::Char('u') if ctrl => self.delete_range(0, self.cursor),
            KeyCode::Char('k') if ctrl => self.delete_range(self.cursor, self.char_len()),
            KeyCode::Char('w') if ctrl => self.delete_range(self.word_start_before(self.cursor), self.cursor),
            KeyCode::Backspace if ctrl || alt => {
                self.delete_range(self.word_start_before(self.cursor), self.cursor)
            }
            KeyCode::Char(_) if ctrl => {}
            KeyCode::Char(c) => {
                let mut buf = [0u8; 4];
                self.insert(c.encode_utf8(&mut buf));
            }
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    self.delete_range(self.cursor - 1, self.cursor);
                }
            }
            KeyCode::Delete => {
                if self.cursor < self.char_len() {
                    self.delete_range(self.cursor, self.cursor + 1);
                }
            }
            KeyCode::Left if ctrl || alt => self.cursor = self.word_start_before(self.cursor),
            KeyCode::Right if ctrl || alt => self.cursor = self.word_end_after(self.cursor),
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.char_len()),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.char_len(),
            KeyCode::Up if !palette.is_empty() => {
                self.palette_sel = if sel == 0 { palette.len() - 1 } else { sel - 1 };
            }
            KeyCode::Down if !palette.is_empty() => self.palette_sel = (sel + 1) % palette.len(),
            KeyCode::Up => self.history_step(true),
            KeyCode::Down => self.history_step(false),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_add(self.view_height.saturating_sub(2).max(1)),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_sub(self.view_height.saturating_sub(2).max(1)),
            KeyCode::Esc => {
                if !palette.is_empty() {
                    self.palette_dismissed = true;
                } else if self.scroll > 0 {
                    self.scroll = 0;
                } else {
                    self.set_input(String::new());
                }
            }
            KeyCode::Tab if !palette.is_empty() => {
                let (name, arg, _) = palette[sel];
                self.set_input(if arg.is_empty() { name.to_string() } else { format!("{name} ") });
            }
            KeyCode::Enter => {
                if !palette.is_empty() {
                    let (name, arg, _) = palette[sel];
                    // A required argument is still to come: complete, don't run.
                    if arg.starts_with('<') {
                        self.set_input(format!("{name} "));
                        return None;
                    }
                    self.set_input(name.to_string());
                }
                let text = self.input.trim().to_string();
                if text.is_empty() {
                    return None;
                }
                if self.history.last() != Some(&text) {
                    // Recall is session-only, independent of the saved profile.
                    if self.history.len() == 500 {
                        self.history.remove(0);
                    }
                    self.history.push(text.clone());
                }
                self.history_pos = None;
                self.draft.clear();
                self.set_input(String::new());
                return Some(Action::Submit(text));
            }
            _ => {}
        }
        None
    }

    // -- drawing -------------------------------------------------------------

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        let (input_lines, cursor_row, cursor_col) = self.input_layout(area.width.saturating_sub(4) as usize);
        let shown_rows = input_lines.len().clamp(1, 5);
        let [header, body, input, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(shown_rows as u16 + 2),
            Constraint::Length(1),
        ])
        .areas(area);

        self.draw_header(f, header);
        self.draw_transcript(f, body);

        // Input box.
        let thinking = matches!(self.status, Status::Thinking);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(fg(if thinking { pal().faint } else { pal().line }))
            .title(Line::from(Span::styled(" you ", fg(pal().green).add_modifier(Modifier::BOLD))));
        let inner = block.inner(input);
        f.render_widget(block, input);
        let first_row = cursor_row.saturating_sub(shown_rows - 1);
        let visible: Vec<Line> = input_lines.into_iter().skip(first_row).take(shown_rows).collect();
        f.render_widget(Paragraph::new(visible), Rect { x: inner.x + 1, width: inner.width.saturating_sub(1), ..inner });
        if !thinking {
            f.set_cursor_position((
                inner.x + 1 + cursor_col as u16,
                inner.y + (cursor_row - first_row) as u16,
            ));
        }

        self.draw_palette(f, body, input);
        self.draw_footer(f, footer);
    }

    /// The input wrapped by character to `width` columns (prefix included),
    /// and the cursor's row and column.
    fn input_layout(&self, width: usize) -> (Vec<Line<'static>>, usize, usize) {
        let usable = width.saturating_sub(2).max(1);
        let prompt = Span::styled("› ", fg(pal().green).add_modifier(Modifier::BOLD));
        if self.input.is_empty() {
            // The longest hint that fits, so it is never cut mid-word.
            let hint = [
                "Ask something, teach me a fact, or type : for commands",
                "Ask, teach, or type : for commands",
                "type : for commands",
            ]
            .into_iter()
            .find(|h| h.chars().count() <= usable)
            .unwrap_or("");
            return (vec![Line::from(vec![prompt, Span::styled(hint, fg(pal().faint))])], 0, 2);
        }
        let mut rows: Vec<String> = vec![String::new()];
        let (mut col, mut cursor) = (0usize, (0usize, 2usize));
        for (i, ch) in self.input.chars().enumerate() {
            let w = ch.width().unwrap_or(0);
            if col + w > usable {
                rows.push(String::new());
                col = 0;
            }
            if i == self.cursor {
                cursor = (rows.len() - 1, col + 2);
            }
            rows.last_mut().expect("never empty").push(ch);
            col += w;
        }
        if self.cursor >= self.char_len() {
            if col >= usable {
                rows.push(String::new());
                col = 0;
            }
            cursor = (rows.len() - 1, col + 2);
        }
        let lines = rows
            .into_iter()
            .enumerate()
            .map(|(i, row)| {
                let lead = if i == 0 { prompt.clone() } else { Span::raw("  ") };
                Line::from(vec![lead, Span::raw(row)])
            })
            .collect();
        (lines, cursor.0, cursor.1)
    }

    fn draw_header(&self, f: &mut Frame, area: Rect) {
        let badge = Span::styled(" ✦ lexi ", Style::new().bg(pal().violet).fg(pal().ink).add_modifier(Modifier::BOLD));
        let subtitle = Span::styled("  grammar · memory · reasoning", fg(pal().dim));
        let counts = format!("{} · {} ", plural(self.facts, "fact"), plural(self.events, "event"));
        let named = format!("{} · {counts}", self.store_name);
        // Most to least informative. The counts outrank the subtitle: they
        // change, the subtitle never does.
        let width = area.width as usize;
        let fits = |l: usize, r: &str| l + 2 + r.chars().count() <= width;
        let with_sub = badge.width() + subtitle.width();
        let (left, right) = if fits(with_sub, &named) {
            (Line::from(vec![badge, subtitle]), named)
        } else if fits(with_sub, &counts) {
            (Line::from(vec![badge, subtitle]), counts)
        } else if fits(badge.width(), &counts) {
            (Line::from(vec![badge]), counts)
        } else {
            (Line::from(vec![badge]), String::new())
        };
        let left_width = (left.width() as u16).min(area.width);
        f.render_widget(Paragraph::new(left), Rect { width: left_width, ..area });
        f.render_widget(
            Paragraph::new(Span::styled(right, fg(pal().dim))).alignment(Alignment::Right),
            Rect { x: area.x + left_width, width: area.width - left_width, ..area },
        );
    }

    fn transcript_lines(&self, width: usize, height: usize) -> Vec<Line<'static>> {
        let mut out: Vec<Line<'static>> = Vec::new();
        let plain = |s: &str, st: Style| vec![(s.to_string(), st)];
        // Walk backward until the visible window is covered. Preserve line
        // order within each item when reversing the collected suffix.
        let needed = height.saturating_add(self.scroll);
        for item in self.items.iter().rev() {
            let start = out.len();
            match item {
                Item::Welcome => {
                    let bar = || vec![Span::styled("▌ ", fg(pal().line))];
                    out.push(Line::default());
                    out.push(Line::from(vec![
                        Span::styled("▌ ", fg(pal().line)),
                        Span::styled("✦ lexi", fg(pal().violet).add_modifier(Modifier::BOLD)),
                        Span::styled(format!("  {}", env!("CARGO_PKG_VERSION")), fg(pal().faint)),
                    ]));
                    out.extend(wrap(
                        &plain(
                            "I check grammar, remember what you teach me, and reason about it — showing my working.",
                            fg(pal().dim),
                        ),
                        width,
                        &bar(),
                        &bar(),
                    ));
                    out.extend(wrap(
                        &[
                            ("try  ".to_string(), fg(pal().faint)),
                            ("is a dog a mammal?".to_string(), fg(pal().teal)),
                            ("  ·  ".to_string(), fg(pal().faint)),
                            (":know wolf".to_string(), fg(pal().teal)),
                            ("  ·  ".to_string(), fg(pal().faint)),
                            (":help".to_string(), fg(pal().teal)),
                        ],
                        width,
                        &bar(),
                        &bar(),
                    ));
                }
                Item::User(text) => {
                    out.push(Line::default());
                    out.extend(wrap(
                        &plain(text, Style::new().add_modifier(Modifier::BOLD)),
                        width,
                        &[Span::styled("› ", fg(pal().green).add_modifier(Modifier::BOLD))],
                        &[Span::raw("  ")],
                    ));
                    out.push(Line::default());
                }
                Item::Entry(Entry::Reply(text)) => out.extend(wrap(
                    &plain(text, Style::new()),
                    width,
                    &[Span::styled("◆ ", fg(pal().violet).add_modifier(Modifier::BOLD))],
                    &[Span::raw("  ")],
                )),
                Item::Entry(Entry::Aside(text)) => out.extend(wrap(
                    &plain(text, fg(pal().dim).add_modifier(Modifier::ITALIC)),
                    width,
                    &[Span::styled("  ↳ ", fg(pal().faint))],
                    &[Span::raw("    ")],
                )),
                Item::Entry(Entry::Detail(lines)) => {
                    for l in lines {
                        let segs: Vec<(String, Style)> = l.iter().map(|s| (s.text.clone(), tone(s.tone))).collect();
                        let hang = " ".repeat(detail_hang(l));
                        out.extend(wrap(
                            &segs,
                            width,
                            &[Span::styled("  │ ", fg(pal().line))],
                            &[Span::styled("  │ ", fg(pal().line)), Span::raw(hang)],
                        ));
                    }
                }
                Item::Entry(Entry::Note(text, t)) => out.extend(wrap(
                    &plain(text, if *t == Tone::Plain { fg(pal().dim) } else { tone(*t) }),
                    width,
                    &[Span::styled("  · ", fg(pal().faint))],
                    &[Span::raw("    ")],
                )),
            }
            out[start..].reverse();
            if out.len() >= needed {
                break;
            }
        }
        out.reverse();
        out
    }

    fn draw_transcript(&mut self, f: &mut Frame, area: Rect) {
        let mut area = Rect { x: area.x + 1, width: area.width.saturating_sub(2), ..area };
        let lines = self.transcript_lines(area.width as usize, area.height as usize);
        // Clamped against the FINAL height below: the box takes rows, and
        // "scrolled to the top" must still reach the top.
        let wanted = self.scroll;
        self.scroll = self.scroll.min(lines.len().saturating_sub(area.height as usize));
        // Scrolled up, the newest message is (at least partly) out of view:
        // pin it in a box at the top, taking rows from the transcript rather
        // than covering any.
        if self.scroll > 0 {
            if let Some(pin) = self.latest_pin(area.width.saturating_sub(2) as usize) {
                let h = (pin.len() as u16 + 2).min(area.height.saturating_sub(3));
                if h >= 3 {
                    let rect = Rect { height: h, ..area };
                    f.render_widget(
                        Paragraph::new(pin).block(
                            Block::bordered()
                                .border_type(BorderType::Rounded)
                                .border_style(fg(pal().line))
                                .title(Span::styled(" latest ", fg(pal().violet).add_modifier(Modifier::BOLD)))
                                .title_bottom(Line::from(Span::styled(" esc to return ", fg(pal().faint))).right_aligned()),
                        ),
                        rect,
                    );
                    area = Rect { y: area.y + h, height: area.height - h, ..area };
                }
            }
        }
        let height = area.height as usize;
        self.view_height = height;
        let max_scroll = lines.len().saturating_sub(height);
        self.scroll = wanted.min(max_scroll);
        let top = max_scroll - self.scroll;
        let visible: Vec<Line> = lines.into_iter().skip(top).take(height).collect();
        f.render_widget(Paragraph::new(visible), area);
    }

    /// The newest message — Lexi's last reply, or the user's own turn while
    /// it is being answered — wrapped to `width`, at most three lines, the
    /// last ending in "…" when cut. None before anything has been said.
    fn latest_pin(&self, width: usize) -> Option<Vec<Line<'static>>> {
        const ROWS: usize = 3;
        let (mark, text, style) = self.items.iter().rev().find_map(|item| match item {
            Item::Entry(Entry::Reply(t)) => {
                Some((Span::styled("◆ ", fg(pal().violet).add_modifier(Modifier::BOLD)), t.clone(), Style::new()))
            }
            Item::User(t) => Some((
                Span::styled("› ", fg(pal().green).add_modifier(Modifier::BOLD)),
                t.clone(),
                Style::new().add_modifier(Modifier::BOLD),
            )),
            _ => None,
        })?;
        let mut lines = wrap(&[(text, style)], width, &[mark], &[Span::raw("  ")]);
        if lines.len() > ROWS {
            lines.truncate(ROWS);
            if let Some(last) = lines.last_mut() {
                let body: String = last.spans.iter().map(|s| s.content.as_ref()).collect();
                let cut = ellipsize(&format!("{} ", body.trim_end()), width.max(1));
                let cut = if cut.ends_with('…') { cut } else { format!("{}…", body.trim_end()) };
                *last = Line::from(Span::raw(cut));
            }
        }
        Some(lines)
    }

    /// The command list, opened just above `anchor` (the rule over the input).
    fn draw_palette(&self, f: &mut Frame, body: Rect, anchor: Rect) {
        let palette = self.palette();
        if palette.is_empty() {
            return;
        }
        let sel = self.palette_sel.min(palette.len() - 1);
        let rows = palette.len().min(8);
        let height = (rows as u16 + 2).min(body.height);
        let width = anchor.width.saturating_sub(2).min(64);
        let rect = Rect { x: anchor.x + 1, y: anchor.y.saturating_sub(height), width, height };
        let first = sel.saturating_sub(rows - 1);
        let name_w = palette.iter().map(|(n, a, _)| n.len() + a.len() + 1).max().unwrap_or(0);
        let lines: Vec<Line> = palette
            .iter()
            .enumerate()
            .skip(first)
            .take(rows)
            .map(|(i, (name, arg, what))| {
                let chosen = i == sel;
                let base = if chosen { Style::new().bg(pal().selected) } else { Style::new() };
                let pad = name_w.saturating_sub(name.len() + arg.len() + 1) + 2;
                let room = (width as usize).saturating_sub(2 + 2 + name_w + 2);
                // Padded to the row's end, so a selected row is highlighted
                // across the whole list and not just under its text.
                // A description too long for the box scrolls (ticker);
                // its first frame is the plain cut-off text.
                if what.chars().count() > room {
                    self.palette_overflow.set(true);
                }
                let step = (self.ticker_epoch.elapsed().as_millis() / TICKER_STEP.as_millis()) as usize;
                let what = format!("{:<room$}", ticker(what, room, step));
                Line::from(vec![
                    Span::styled(if chosen { "▸ " } else { "  " }, base.fg(pal().violet)),
                    Span::styled(*name, base.fg(pal().teal).add_modifier(Modifier::BOLD)),
                    Span::styled(format!(" {arg}{}", " ".repeat(pad)), base.fg(pal().dim)),
                    Span::styled(what, base.fg(if chosen { Color::Reset } else { pal().dim })),
                ])
                .style(base)
            })
            .collect();
        f.render_widget(Clear, rect);
        f.render_widget(
            Paragraph::new(lines).block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(fg(pal().line))
                    .title(Span::styled(
                        // Say when the list is longer than the box, or the
                        // commands past the eighth are simply invisible.
                        if palette.len() > rows {
                            format!(" commands · {}/{} ", sel + 1, palette.len())
                        } else {
                            " commands ".to_string()
                        },
                        fg(pal().dim),
                    ))
                    .title_bottom(Line::from(Span::styled(" tab complete · esc close ", fg(pal().faint))).right_aligned()),
            ),
            rect,
        );
    }

    fn draw_footer(&self, f: &mut Frame, area: Rect) {
        let pairs: &[(&str, &str)] = if self.scroll > 0 {
            &[("esc", " back to latest"), ("pgup/pgdn", " scroll")]
        } else {
            &[("enter", " send"), (":", " commands"), ("↑↓", " history"), ("pgup/pgdn", " scroll"), ("ctrl+c", " quit")]
        };
        let status = match &self.status {
            Status::SaveFailed => Span::styled("! save failed ", fg(pal().rose)),
            Status::Ready => Span::styled("● ready ", fg(pal().green)),
            Status::Thinking => Span::styled("◌ thinking… ", fg(pal().amber)),
            Status::Flash(msg, _) => Span::styled(format!("✓ {msg} "), fg(pal().green)),
        };
        let room = (area.width as usize).saturating_sub(status.width() + 2);
        let mut spans = vec![Span::raw(" ")];
        let mut used = 1;
        if self.scroll > 0 {
            let up = format!("▲ {} lines up  ", self.scroll);
            used += up.chars().count();
            spans.push(Span::styled(up, fg(pal().amber)));
        }
        for (i, (k, label)) in pairs.iter().enumerate() {
            let sep = if i == 0 { "" } else { " · " };
            let w = sep.chars().count() + k.chars().count() + label.chars().count();
            if used + w > room {
                break;
            }
            used += w;
            spans.push(Span::styled(sep, fg(pal().faint)));
            spans.push(Span::styled(*k, fg(pal().dim).add_modifier(Modifier::BOLD)));
            spans.push(Span::styled(*label, fg(pal().faint)));
        }
        f.render_widget(Paragraph::new(Line::from(status)).alignment(Alignment::Right), area);
        f.render_widget(Paragraph::new(Line::from(spans)), Rect { width: (used as u16).min(area.width), ..area });
    }
}

/// How far a wrapped detail line's continuation is indented: under the
/// VALUE of a labelled row ("is:      A wolf is…"), else two past the row's
/// own indentation ("  · warm-blooded…").
fn detail_hang(line: &super::out::Line) -> usize {
    use unicode_width::UnicodeWidthStr;
    match line.first() {
        Some(first) if first.tone == Tone::Bold && line.len() > 1 => first.text.width(),
        Some(first) => first.text.len() - first.text.trim_start().len() + 2,
        None => 0,
    }
}

/// "1 fact", "2 facts".
fn plural(n: usize, noun: &str) -> String {
    if n == 1 { format!("1 {noun}") } else { format!("{n} {noun}s") }
}

/// How often the command list's ticker advances one column.
const TICKER_STEP: Duration = Duration::from_millis(150);
/// Steps the ticker rests at each end, so either end can be read.
const TICKER_HOLD: usize = 8;

/// `text` in a window of `cols` columns at ticker step `step`: it holds at
/// the start, scrolls one column a step until the end shows, holds there,
/// then starts over. A "…" marks hidden text on either side. Text that fits
/// is returned whole, and step 0 is exactly `ellipsize`.
fn ticker(text: &str, cols: usize, step: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= cols || cols < 3 {
        return ellipsize(text, cols);
    }
    let overflow = chars.len() - cols;
    let cycle = TICKER_HOLD + overflow + TICKER_HOLD;
    let offset = (step % cycle).saturating_sub(TICKER_HOLD).min(overflow);
    let mut window: Vec<char> = chars[offset..offset + cols].to_vec();
    if offset > 0 {
        window[0] = '…';
    }
    if offset < overflow {
        window[cols - 1] = '…';
    }
    window.into_iter().collect()
}

/// `text` cut to `cols` columns, with an ellipsis when anything was cut.
fn ellipsize(text: &str, cols: usize) -> String {
    if text.chars().count() <= cols {
        return text.to_string();
    }
    let mut out: String = text.chars().take(cols.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn draw_splash(f: &mut Frame, frame: usize, elapsed: Duration) {
    let area = f.area();
    let y = area.y + area.height / 2;
    let lines = vec![
        Line::from(Span::styled(" ✦ lexi ", Style::new().bg(pal().violet).fg(pal().ink).add_modifier(Modifier::BOLD))),
        Line::default(),
        Line::from(vec![
            Span::styled(SPINNER[frame % SPINNER.len()], fg(pal().violet)),
            Span::styled(" loading the lexicon and patterns", fg(pal().dim)),
        ]),
        Line::from(Span::styled(format!("{:.1}s", elapsed.as_secs_f32()), fg(pal().faint))),
    ];
    let rect = Rect { x: area.x, y: y.saturating_sub(2), width: area.width, height: 4.min(area.height) };
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), rect);
}

#[cfg(test)]
mod shots;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::out::{line, seg};
    use ratatui::backend::TestBackend;

    #[test]
    fn the_ticker_scrolls_cut_text_and_leaves_short_text_alone() {
        let text = "the quick brown fox jumps over the lazy dog";
        // Fits: unchanged, whatever the step.
        assert_eq!(ticker("short", 10, 37), "short");
        // Step 0 (and the whole first hold) is the plain cut-off text.
        assert_eq!(ticker(text, 12, 0), ellipsize(text, 12));
        assert_eq!(ticker(text, 12, TICKER_HOLD - 1), ellipsize(text, 12));
        // Mid-scroll: hidden text on both sides is marked.
        let mid = ticker(text, 12, TICKER_HOLD + 5);
        assert!(mid.starts_with('…') && mid.ends_with('…'), "{mid}");
        assert_eq!(mid.chars().count(), 12);
        // The end is reached and held, with the last word readable…
        let overflow = text.chars().count() - 12;
        let end = ticker(text, 12, TICKER_HOLD + overflow);
        assert!(end.ends_with("lazy dog") && end.starts_with('…'), "{end}");
        assert_eq!(ticker(text, 12, TICKER_HOLD + overflow + TICKER_HOLD - 1), end);
        // …and then it starts over.
        assert_eq!(ticker(text, 12, 2 * TICKER_HOLD + overflow), ellipsize(text, 12));
    }

    #[test]
    fn scrolling_up_pins_the_latest_message() {
        let mut app = App::blank("test.postcard");
        for i in 0..30 {
            app.items.push(Item::User(format!("question number {i}")));
            app.items.push(Item::Entry(Entry::Reply(format!("answer number {i}"))));
        }
        // At the bottom: no box — the latest message is in view.
        let bottom = screen(&mut app, 60, 20);
        assert!(!bottom.iter().any(|l| l.contains("latest")), "{bottom:#?}");
        assert!(bottom.iter().any(|l| l.contains("answer number 29")));
        // Scrolled up past it: the box is pinned at the top of the transcript
        // and shows the newest reply, which the transcript no longer does.
        app.scroll = 20;
        let up = screen(&mut app, 60, 20);
        let at = up.iter().position(|l| l.contains("latest")).expect("a pinned box");
        assert!(at <= 2, "the box sits at the top: {up:#?}");
        assert!(up[at + 1].contains("answer number 29"), "{up:#?}");
        assert_eq!(up.iter().filter(|l| l.contains("answer number 29")).count(), 1);
        // A long reply is cut to three lines.
        app.items.push(Item::Entry(Entry::Reply("word ".repeat(80))));
        let long = screen(&mut app, 60, 20);
        let at = long.iter().position(|l| l.contains("latest")).unwrap();
        assert!(long[at + 3].contains('…'), "{long:#?}");
        assert!(long[at + 4].contains("esc to return"), "{long:#?}");
    }

    #[test]
    fn only_a_cut_row_makes_the_list_tick() {
        let mut app = App::blank("test.postcard");
        app.input = ":".into();
        screen(&mut app, 40, 20);
        assert!(app.palette_overflow.get(), "a narrow list cuts descriptions");
        let mut app = App::blank("test.postcard");
        app.input = ":".into();
        screen(&mut app, 200, 20);
        assert!(!app.palette_overflow.get(), "a wide list shows every description whole");
    }

    fn screen(app: &mut App, w: u16, h: u16) -> Vec<String> {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| app.draw(f)).unwrap();
        let buf = t.backend().buffer().clone();
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>().trim_end().to_string())
            .collect()
    }

    fn sample() -> App {
        let mut app = App::blank("/nonexistent/test.postcard");
        app.items.push(Item::User("Is a whale a fish?".into()));
        app.items.push(Item::Entry(Entry::Reply(
            "No — a whale is a mammal, and nothing is both a mammal and a fish.".into(),
        )));
        app.items.push(Item::User(":know wolf".into()));
        app.items.push(Item::Entry(Entry::Detail(vec![
            line([seg("is:      ", Tone::Bold), seg("A wolf is a canine, and so a mammal.", Tone::Accent)]),
            line([seg("  · ", Tone::Dim), seg("warm-blooded         ", Tone::Accent), seg("inherited from mammal", Tone::Dim)]),
        ])));
        app.items.push(Item::Entry(Entry::Aside("Odd, but I'll take it.".into())));
        app
    }

    #[test]
    fn a_conversation_renders_with_its_markers() {
        let rows = screen(&mut sample(), 60, 24);
        let all = rows.join("\n");
        if std::env::var("LEXI_TUI_DUMP").is_ok() {
            println!("{all}");
        }
        assert!(rows[0].contains("✦ lexi") && rows[0].contains("0 facts"), "{all}");
        // The file name is shown only when there is room for it.
        assert!(!rows[0].contains("test.postcard"), "{all}");
        assert!(screen(&mut sample(), 100, 24)[0].contains("test.postcard · 0 facts"));
        assert!(all.contains("› Is a whale a fish?"), "{all}");
        assert!(all.contains("◆ No — a whale is a mammal"), "{all}");
        assert!(all.contains("│ is:"), "{all}");
        assert!(all.contains("↳ Odd, but I'll take it."), "{all}");
        assert!(rows[23].contains("ready"), "{all}");
    }

    #[test]
    fn typing_a_colon_opens_the_command_list_and_tab_completes() {
        let mut app = sample();
        app.insert(":kn");
        let all = screen(&mut app, 60, 24).join("\n");
        if std::env::var("LEXI_TUI_DUMP").is_ok() {
            println!("{all}");
        }
        assert!(all.contains("commands") && all.contains(":know"), "{all}");
        app.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.input, ":know ");
        assert!(app.palette().is_empty(), "a space closes the list");
    }

    #[test]
    fn enter_on_a_command_needing_an_argument_completes_instead_of_running() {
        let mut app = sample();
        app.insert(":se");
        assert!(app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)).is_none());
        assert_eq!(app.input, ":sense ");
        app.set_input(":fa".into());
        match app.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)) {
            Some(Action::Submit(t)) => assert_eq!(t, ":facts"),
            _ => panic!("an argument-free command runs on enter"),
        }
    }

    #[test]
    fn the_theme_follows_the_terminal_background() {
        assert!(!light_background(None, None), "dark is the default");
        assert!(light_background(None, Some("0;15")));
        assert!(light_background(None, Some("0;default;7")));
        assert!(!light_background(None, Some("15;0")));
        assert!(!light_background(None, Some("garbage")));
        // An explicit choice beats the terminal's report.
        assert!(light_background(Some("LIGHT"), Some("15;0")));
        assert!(!light_background(Some("dark"), Some("0;15")));
    }

    #[test]
    fn history_recalls_and_restores_the_draft() {
        let mut app = App::blank("/nonexistent/test.postcard");
        app.history = vec!["first".into(), "second".into()];
        app.insert("draft");
        app.on_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(app.input, "second");
        app.on_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(app.input, "first");
        app.on_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        app.on_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(app.input, "draft");
    }

    #[test]
    fn clear_drops_recalled_text_and_draft() {
        let mut app = sample();
        app.history.push("private".into());
        app.insert("draft");
        app.history_step(true);
        app.clear_screen();
        app.history_step(true);
        assert!(app.input.is_empty() && app.history.is_empty() && app.draft.is_empty());
        assert!(app.history_pos.is_none());
        assert_eq!(app.items.len(), 1);
    }

    #[test]
    fn failed_save_has_no_success_indicator() {
        let mut app = sample();
        app.status = Status::SaveFailed;
        let footer = screen(&mut app, 100, 24).pop().unwrap();
        assert!(footer.contains("save failed") && !footer.contains("✓"));
    }

    #[test]
    fn limited_wrapping_preserves_the_visible_rows() {
        let mut app = sample();
        for i in 0..50 {
            app.items.push(Item::User(format!("message {i} with multiple wrapped lines")));
        }
        let full = app.transcript_lines(15, usize::MAX);
        for scroll in [0, 1, 10, 43, usize::MAX] {
            app.scroll = scroll;
            let suffix = app.transcript_lines(15, 8);
            assert!(full.ends_with(&suffix));
            assert!(suffix.len() >= full.len().min(scroll.saturating_add(8)));
            if scroll == 0 {
                assert!(suffix.len() < full.len());
            }
        }
    }

    #[test]
    fn a_long_conversation_scrolls_and_clamps() {
        let mut app = sample();
        for i in 0..40 {
            app.items.push(Item::Entry(Entry::Reply(format!("reply {i}"))));
        }
        app.scroll = 10_000;
        let all = screen(&mut app, 60, 24).join("\n");
        assert!(all.contains("✦ lexi  0."), "scrolled to the top shows the welcome: {all}");
        assert!(all.contains("lines up"), "{all}");
        app.scroll = 0;
        let all = screen(&mut app, 60, 24).join("\n");
        assert!(all.contains("reply 39"), "{all}");
    }
}
