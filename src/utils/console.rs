// utils/console.rs - Console UI for command execution

use colored::*;
use std::io::{self, Write};

pub struct Console {
    running: bool,
}

impl Console {
    pub fn new() -> Self {
        Self { running: false }
    }
    
    pub fn start(&mut self) {
        self.running = true;
        println!("{}", "┌─────────────────────────────────────────────────┐".cyan());
        println!("{}", "│              CONSOLE MODE ACTIVE                  │".cyan().bold());
        println!("{}", "│  Type 'quit' to return to interactive shell      │".cyan());
        println!("{}", "│  Type 'help' for console commands                │".cyan());
        println!("{}", "└─────────────────────────────────────────────────┘".cyan());
        println!();
        
        while self.running {
            print!("{} ", "Console >".purple().bold());
            io::stdout().flush().unwrap();
            
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            
            match input {
                "quit" | "exit" => {
                    self.running = false;
                    println!("{}", "┌─────────────────────────────────────────────────┐".cyan());
                    println!("{}", "│           EXITING CONSOLE MODE                  │".cyan());
                    println!("{}", "│  Returning to interactive shell...              │".cyan());
                    println!("{}", "└─────────────────────────────────────────────────┘".cyan());
                    println!();
                }
                "help" => self.print_help(),
                "clear" => {
                    print!("\x1B[2J\x1B[1;1H");
                    io::stdout().flush().unwrap();
                }
                _ => {
                    if !input.is_empty() {
                        println!("{}", format!("Unknown command: {}. Type 'help' for available commands.", input).yellow());
                    }
                }
            }
        }
    }
    
    fn print_help(&self) {
        println!();
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!("{}", "                   CONSOLE COMMANDS".cyan().bold());
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!();
        println!("  {} - Exit console mode", "quit".yellow());
        println!("  {} - Show this help message", "help".yellow());
        println!("  {} - Clear the screen", "clear".yellow());
        println!();
        println!("{}", "════════════════════════════════════════════════════════".cyan());
        println!();
    }
}