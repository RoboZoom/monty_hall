mod game_stats;
mod guessing;

use std::env;
use console::Term;

use colored::Colorize;
use game_stats::{GameResult, GameStats};
use guessing::GuessingGame;

fn main() {
    let cli_args: Vec<String>= env::args().collect();
    let mut stats = GameStats::new();
    clear_screen();

    let num_iters: i32 = cli_args[1].parse::<i32>().expect("User input not a valid integer.");


    for i in 0..num_iters {
        match play_guessing_game() {
            Some(result) => stats = GameStats::add_game(stats, result),
            None => exit_program(stats),
        }
        let count = i + 1;
        println!("{} Game(s) Played! | {} Game(s) remain!",count, num_iters - count);
    }
        
    exit_program(stats);
}

fn clear_screen() {
    let term = Term::stdout();
    let _ = term.clear_screen();
}

fn play_guessing_game() -> Option<GameResult> {
    let game_size = 3;
    let mut game = GuessingGame::new(game_size);
    println!("{}", game.render());

    let init_prompt = "Which box do you think contains a prize? Press 'x' to exit.";
    let first_choice = get_num_response(init_prompt, game_size)?;

    game = game.choose_and_eliminate(first_choice);
    println!("{}", game.render());

    let change_prompt = "Exciting news! One box without the prize has been eliminated. Do you wish to change your guess to the other box? (y/n, or 'x' to exit)";
    let changed_pick = get_change_response(change_prompt)?;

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

fn get_num_response(prompt: &str, max_entry: usize) -> Option<usize> {
    let term = Term::stdout();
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
                println!("Invalid input. Please input a number 0..{max_entry}.");
            }
            Ok(_) => println!("Invalid input. Please input a number 0..{max_entry}."),
            Err(_) => println!("Something went wrong. Try again."),
        }
    }
}

fn exit_program(stats: GameStats) -> ! {
    let output = stats.get_summary_stats().render();
    print!("{output}");
    std::process::exit(0);
}
