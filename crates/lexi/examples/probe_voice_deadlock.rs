//! Throwaway probe: does the `:voice` / `:rate` / `:pitch` command shape in
//! examples/lexi.rs self-deadlock?
//!
//! It mirrors lexi.rs exactly: a `Lazy<Mutex<_>>` static, a `speak()` that locks
//! it to read the rate/pitch, and a caller that invokes `speak()` while still
//! holding its own guard. A watchdog thread reports the hang instead of letting
//! the probe wedge forever.
//!
//! Control: the SAME call made after the guard is dropped (the idiom already
//! used at lexi.rs:1095) must complete. That isolates guard-lifetime as the
//! cause rather than anything about the mutex or espeak itself.

use once_cell::sync::Lazy;
use std::sync::Mutex;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

struct Memory {
    voice_enabled: bool,
    voice_rate: f32,
    voice_pitch: i32,
}

static MEMORY: Lazy<Mutex<Memory>> = Lazy::new(|| {
    Mutex::new(Memory { voice_enabled: true, voice_rate: 1.0, voice_pitch: 0 })
});

/// Stands in for VoiceManager::speak — the espeak call is irrelevant, the lock is not.
fn speak(_text: &str) {
    if let Ok(memory) = MEMORY.lock() {
        let _ = (memory.voice_rate, memory.voice_pitch);
    }
}

/// The CURRENT shape at lexi.rs:975-983 — speak() called with the guard alive.
fn guard_held() {
    if let Ok(mut memory) = MEMORY.lock() {
        memory.voice_enabled = !memory.voice_enabled;
        let enabled = memory.voice_enabled;
        if enabled {
            speak("Voice enabled.");
        }
    }
}

/// The CONTROL / proposed fix — read the flag out, drop the guard, then speak.
fn guard_dropped() {
    let enabled = {
        match MEMORY.lock() {
            Ok(mut memory) => {
                memory.voice_enabled = !memory.voice_enabled;
                memory.voice_enabled
            }
            Err(_) => return,
        }
    };
    if enabled {
        speak("Voice enabled.");
    }
}

fn run(name: &str, f: fn()) {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        f();
        let _ = tx.send(());
    });
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(()) => println!("  {name:<22} completed"),
        Err(_) => println!("  {name:<22} DEADLOCK (no progress in 3s)"),
    }
}

fn main() {
    println!("=== probe: reentrant MEMORY.lock() across speak() ===");
    // Control FIRST: a deadlocked thread never releases MEMORY, so running the
    // buggy case first would wedge the control too and prove nothing.
    run("guard dropped (fix)", guard_dropped);
    run("guard held (current)", guard_held);
}
