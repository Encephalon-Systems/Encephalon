//! Lexi's front ends. `session` answers a turn and returns `out::Entry`s;
//! `plain` prints them as the line REPL, `tui` draws them full-screen.

pub mod out;
pub mod plain;
pub mod session;
pub mod tui;
mod wrap;
