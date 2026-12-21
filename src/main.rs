use std::{os::macos::raw::stat, print, println};

use console::Term;

use crate::guessing::GuessingGame;

mod guessing;

struct GameStats {
    wins: usize,
    total_games: usize,
}

fn main() {}

fn play_guessing_game() -> bool {
    let game_size = 3;
    let mut stats: GameStats;
    stats.total_games = 0;
    stats.wins = 0;

    let mut game = guessing::GuessingGame::new(game_size);
    GuessingGame::render(&game);
    let first = "Which box do you think contains a prize? Press 'x' to exit.";
    let r = get_num_response(first.to_string(), game_size);
    match r {
        Some(n) => {
            game = GuessingGame::choose_and_eliminate(&game, index);
        }
        None => exit_program(stats),
    }
}

fn get_num_response(prompt: String, max_entry: usize) -> Option<usize> {
    let term = Term::stdout();
    println!("{prompt}");
    if let Ok(c) = term.read_char() {
        match c {
            '0'..='9' => {
                let index = c.to_digit(10).unwrap() as usize;
                println!("Chose box {index}");
                return Some(index);
            }
            'x' | 'X' => {
                return None;
            }
            _ => {
                println!("Invalid input. Please input a number 0 .. {max_entry}");
                get_num_response(prompt, max_entry)
            }
        }
    } else {
        print!("Something went wrong.  Try again.");
        get_num_response(prompt, max_entry)
    }
}

fn exit_program(stats: GameStats) -> ! {
    println!("Total Games Played: {}", stats.total_games);
    println!("Total Wins: {}", stats.wins);

    let win_percentage: f32 = if stats.total_games > 0 {
        (stats.wins as f32 / stats.total_games as f32) * 100.0
    } else {
        0.0
    };

    println!("Win Percentage: {:.1}%", win_percentage);
    std::process::exit(0);
}
