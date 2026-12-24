# Monty Hall Simulator

An interactive command-line implementation of the [Monty Hall problem](https://en.wikipedia.org/wiki/Monty_Hall_problem) written in Rust. Play multiple rounds to see firsthand how switching boxes compares to staying with your initial choice.

## Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install)

## Installation

Clone the repository and build the project:

```sh
cargo build
```

## Usage

Run the simulator with the number of rounds you want to play:

```sh
cargo run -- <num_trials>
```

Examples:

```sh
cargo run -- 50   # Play 50 rounds
cargo run -- 3    # Play 3 rounds
```

### How to Play

1. Choose a box (`0`, `1`, or `2`).
2. One unchosen box without the prize is eliminated.
3. Choose whether to switch to the remaining box (`y`) or stay with your original pick (`n`).
4. Press `x` at any prompt to exit early.

After all rounds finish (or when you exit), the program displays a summary comparing your win rates when **switching** versus **staying**.

## Running Tests

```sh
cargo test
```

## Project Structure

- `src/main.rs` — CLI argument parsing, game loop, and terminal input handling
- `src/guessing.rs` — Core game state and ASCII box rendering
- `src/game_stats.rs` — Win/loss tracking and summary statistics rendering