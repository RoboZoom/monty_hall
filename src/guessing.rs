//! Core game state and ASCII rendering for the Monty Hall guessing game.

use std::array;

use colored::Colorize;

/// Represents a single round of the box-guessing (Monty Hall) game.
pub struct GuessingGame {
    num_boxes: usize,
    prize_index: usize,
    chosen_index: Option<usize>,
    active_indices: Vec<usize>,
}

impl GuessingGame {
    /// Creates a new game with `num_boxes` boxes and randomly hides one prize.
    ///
    /// # Panics
    ///
    /// Panics if `num_boxes` is outside the range `3..=10`.
    pub fn new(num_boxes: usize) -> Self {
        assert!(
            (3..=10).contains(&num_boxes),
            "Number of boxes must be between 3 and 10 (got {num_boxes})"
        );

        Self {
            num_boxes,
            prize_index: rand::random_range(0..num_boxes),
            chosen_index: None,
            active_indices: (0..num_boxes).collect(),
        }
    }

    /// Records the player's initial box choice and eliminates one unchosen,
    /// non-prize box from play.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds.
    pub fn choose_and_eliminate(&mut self, index: usize) {
        assert!(index < self.num_boxes, "Choice index {index} is out of bounds");

        self.chosen_index = Some(index);

        let candidates: Vec<usize> = self
            .active_indices
            .iter()
            .copied()
            .filter(|&i| i != index && i != self.prize_index)
            .collect();

        if !candidates.is_empty() {
            let to_remove = candidates[rand::random_range(0..candidates.len())];
            self.active_indices.retain(|&i| i != to_remove);
        }
    }

    /// Finalizes the round, optionally switching to another remaining box,
    /// and returns `true` if the final choice contains the prize.
    ///
    /// # Panics
    ///
    /// Panics if no initial choice was made or no other active box is available when switching.
    pub fn evaluate_choice(&mut self, switch: bool) -> bool {
        let chosen = self.chosen_index.expect("No initial choice was made");

        let final_index = if switch {
            *self
                .active_indices
                .iter()
                .find(|&&i| i != chosen)
                .expect("No other active box to switch to")
        } else {
            chosen
        };

        self.chosen_index = Some(final_index);
        final_index == self.prize_index
    }

    /// Renders all currently active boxes, highlighting the player's selection if one exists.
    pub fn render(&self) -> String {
        let mut rows: [String; 5] = array::from_fn(|_| String::new());

        for &idx in &self.active_indices {
            let num = format!("{idx:^3}");

            if self.chosen_index == Some(idx) {
                let border = "║".bright_green().bold();
                rows[0].push_str(&format!("{} ", "╔═════╗".bright_green().bold()));
                rows[1].push_str(&format!("{border}{}{border} ", "┌───┐".yellow()));
                rows[2].push_str(&format!(
                    "{border}{}{}{}{border} ",
                    "│".yellow(),
                    num.bright_yellow().bold(),
                    "│".yellow()
                ));
                rows[3].push_str(&format!("{border}{}{border} ", "└───┘".yellow()));
                rows[4].push_str(&format!("{} ", "╚═════╝".bright_green().bold()));
            } else {
                rows[0].push_str("        ");
                rows[1].push_str(&format!(" {}  ", "┌───┐".cyan()));
                rows[2].push_str(&format!(" {}{}{}  ", "│".cyan(), num.white(), "│".cyan()));
                rows[3].push_str(&format!(" {}  ", "└───┘".cyan()));
                rows[4].push_str("        ");
            }
        }

        rows.join("\n")
    }

    /// Renders all boxes with the prize location and final outcome revealed.
    pub fn render_reveal(&self) -> String {
        let mut rows: [String; 6] = array::from_fn(|_| String::new());

        for idx in 0..self.num_boxes {
            let is_chosen = self.chosen_index == Some(idx);
            let is_prize = idx == self.prize_index;
            let is_active = self.active_indices.contains(&idx);

            let symbol = if is_prize {
                " ★ ".bright_yellow().bold()
            } else if is_chosen {
                " ✖ ".bright_red().bold()
            } else {
                " · ".dimmed()
            };

            if is_chosen {
                let border_color = |s: &str| {
                    if is_prize {
                        s.bright_green().bold()
                    } else {
                        s.bright_red().bold()
                    }
                };
                let box_edge = |s: &str| {
                    if is_prize {
                        s.bright_yellow()
                    } else {
                        s.red()
                    }
                };
                let b = border_color("║");

                rows[0].push_str(&format!("{} ", border_color("╔═════╗")));
                rows[1].push_str(&format!("{b}{}{b} ", box_edge("┌───┐")));
                rows[2].push_str(&format!("{b}{}{symbol}{}{b} ", box_edge("│"), box_edge("│")));
                rows[3].push_str(&format!("{b}{}{b} ", box_edge("└───┘")));
                rows[4].push_str(&format!("{} ", border_color("╚═════╝")));

                let label = if is_prize {
                    format!("{:^7} ", "WIN").bright_green().bold()
                } else {
                    format!("{:^7} ", "YOU").bright_red().bold()
                };
                rows[5].push_str(&format!("{label}"));
            } else if is_prize {
                rows[0].push_str("        ");
                rows[1].push_str(&format!(" {}  ", "┌───┐".bright_yellow().bold()));
                rows[2].push_str(&format!(
                    " {}{symbol}{}  ",
                    "│".bright_yellow().bold(),
                    "│".bright_yellow().bold()
                ));
                rows[3].push_str(&format!(" {}  ", "└───┘".bright_yellow().bold()));
                rows[4].push_str("        ");
                rows[5].push_str(&format!("{}", format!("{:^7} ", "PRIZE").bright_yellow().bold()));
            } else {
                let edge = |s: &str| if is_active { s.cyan() } else { s.dimmed() };
                rows[0].push_str("        ");
                rows[1].push_str(&format!(" {}  ", edge("┌───┐")));
                rows[2].push_str(&format!(" {}{symbol}{}  ", edge("│"), edge("│")));
                rows[3].push_str(&format!(" {}  ", edge("└───┘")));
                rows[4].push_str("        ");
                rows[5].push_str(&format!("{}", format!("{idx:^7} ").dimmed()));
            }
        }

        rows.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to build a deterministic game with a fixed prize location.
    fn game_with_prize(num_boxes: usize, prize_index: usize) -> GuessingGame {
        GuessingGame {
            num_boxes,
            prize_index,
            chosen_index: None,
            active_indices: (0..num_boxes).collect(),
        }
    }

    #[test]
    fn new_initializes_valid_state() {
        let game = GuessingGame::new(3);
        assert_eq!(game.num_boxes, 3);
        assert!(game.prize_index < 3);
        assert_eq!(game.chosen_index, None);
        assert_eq!(game.active_indices, vec![0, 1, 2]);
    }

    #[test]
    #[should_panic(expected = "Number of boxes must be between 3 and 10")]
    fn new_panics_below_min_boxes() {
        GuessingGame::new(2);
    }

    #[test]
    #[should_panic(expected = "Number of boxes must be between 3 and 10")]
    fn new_panics_above_max_boxes() {
        GuessingGame::new(11);
    }

    #[test]
    fn choose_and_eliminate_never_removes_chosen_or_prize() {
        for prize in 0..3 {
            for choice in 0..3 {
                let mut game = game_with_prize(3, prize);
                game.choose_and_eliminate(choice);

                assert_eq!(game.chosen_index, Some(choice));
                assert_eq!(game.active_indices.len(), 2);
                assert!(game.active_indices.contains(&choice));
                assert!(game.active_indices.contains(&prize));
            }
        }
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn choose_and_eliminate_panics_out_of_bounds() {
        let mut game = GuessingGame::new(3);
        game.choose_and_eliminate(3);
    }

    #[test]
    fn evaluate_choice_when_initial_pick_is_prize() {
        let mut stay_game = game_with_prize(3, 1);
        stay_game.choose_and_eliminate(1);
        assert!(stay_game.evaluate_choice(false));
        assert_eq!(stay_game.chosen_index, Some(1));

        let mut switch_game = game_with_prize(3, 1);
        switch_game.choose_and_eliminate(1);
        assert!(!switch_game.evaluate_choice(true));
        assert_ne!(switch_game.chosen_index, Some(1));
    }

    #[test]
    fn evaluate_choice_when_initial_pick_is_not_prize() {
        let mut stay_game = game_with_prize(3, 2);
        stay_game.choose_and_eliminate(0);
        assert!(!stay_game.evaluate_choice(false));
        assert_eq!(stay_game.chosen_index, Some(0));

        let mut switch_game = game_with_prize(3, 2);
        switch_game.choose_and_eliminate(0);
        assert!(switch_game.evaluate_choice(true));
        assert_eq!(switch_game.chosen_index, Some(2));
    }

    #[test]
    #[should_panic(expected = "No initial choice was made")]
    fn evaluate_choice_panics_without_initial_choice() {
        let mut game = GuessingGame::new(3);
        game.evaluate_choice(false);
    }

    #[test]
    fn render_and_render_reveal_produce_expected_row_counts() {
        let mut game = game_with_prize(3, 0);
        assert_eq!(game.render().lines().count(), 5);

        game.choose_and_eliminate(1);
        assert_eq!(game.render().lines().count(), 5);

        game.evaluate_choice(true);
        let reveal = game.render_reveal();
        assert_eq!(reveal.lines().count(), 6);
        assert!(reveal.contains("WIN"));
    }
}