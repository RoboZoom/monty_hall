//! Interactive CLI implementation of the Monty Hall guessing game.
//!
//! Run with the number of rounds to play as the first command-line argument:
//! ```sh
//! cargo run -- 10
//! ```

mod game_stats;
mod guessing;

use std::env;
use std::process;

use colored::Colorize;
use console::Term;

use game_stats::{GameResult, GameStats};
use guessing::GuessingGame;

/// Number of boxes presented in each round.
const GAME_SIZE: usize = 3;

fn main() {
    let num_iters = parse_num_rounds();
    let mut stats = GameStats::new();

    clear_screen();

    for i in 0..num_iters {
        match play_guessing_game() {
            Some(result) => stats.add_game(result),
            None => break,
        }

        let played = i + 1;
        println!(
            "{played} Game(s) Played! | {} Game(s) remain!",
            num_iters - played
        );
    }

    print!("{}", stats.get_summary_stats().render());
}

/// Parses the number of rounds from the first CLI argument, exiting on invalid input.
fn parse_num_rounds() -> usize {
    let arg = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: {} <num_games>", env::args().next().unwrap_or_default());
        process::exit(1);
    });

    arg.parse::<usize>().unwrap_or_else(|_| {
        eprintln!("Error: '{arg}' is not a valid non-negative integer.");
        process::exit(1);
    })
}

/// Clears the terminal screen.
fn clear_screen() {
    let _ = Term::stdout().clear_screen();
}

/// Runs a single interactive round, returning `None` if the user exits early.
fn play_guessing_game() -> Option<GameResult> {
    let mut game = GuessingGame::new(GAME_SIZE);
    println!("{}", game.render());

    let first_choice = get_num_response(
        "Which box do you think contains a prize? Press 'x' to exit.",
        GAME_SIZE,
    )?;

    game.choose_and_eliminate(first_choice);
    println!("{}", game.render());

    let changed_pick = get_change_response(
        "Exciting news! One box without the prize has been eliminated. \
         Do you wish to change your guess to the other box? (y/n, or 'x' to exit)",
    )?;

    let win = game.evaluate_choice(changed_pick);
    clear_screen();
    println!("\n{}", game.render_reveal());

    if win {
        println!("\n{}\n", "★ You won! ★".bright_green().bold());
    } else {
        println!("\n{}\n", "✖ Sorry, you lost!".bright_red().bold());
    }

    println!("{}\n", "─".repeat(52).dimmed());

    Some(GameResult { win, changed_pick })
}

/// Prompts the user for a yes (`y`), no (`n`), or exit (`x`) keypress.
fn get_change_response(prompt: &str) -> Option<bool> {
    let term = Term::stdout();
    loop {
        println!("{prompt}");
        match term.read_char() {
            Ok('y' | 'Y') => return Some(true),
            Ok('n' | 'N') => return Some(false),
            Ok('x' | 'X') => return None,
            Ok(_) => println!("Invalid input. Please enter 'y', 'n', or 'x'."),
            Err(_) => println!("Something went wrong. Try again."),
        }
    }
}

/// Prompts the user for a box index in `0..max_entry`, or `x` to exit.
fn get_num_response(prompt: &str, max_entry: usize) -> Option<usize> {
    let term = Term::stdout();
    let max_idx = max_entry - 1;

    loop {
        println!("{prompt}");
        match term.read_char() {
            Ok('x' | 'X') => return None,
            Ok(c) if c.is_ascii_digit() => {
                let index = c.to_digit(10).unwrap() as usize;
                if index < max_entry {
                    println!("Chose box {index}");
                    return Some(index);
                }
                println!("Invalid input. Please enter a number from 0 to {max_idx}.");
            }
            Ok(_) => println!("Invalid input. Please enter a number from 0 to {max_idx}."),
            Err(_) => println!("Something went wrong. Try again."),
        }
    }
}