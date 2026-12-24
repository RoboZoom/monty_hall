//! Tracks and renders win/loss statistics for the Monty Hall guessing game.

use colored::{Color, Colorize};

/// The outcome of a single round.
#[derive(Debug, Clone, Copy)]
pub struct GameResult {
    /// Whether the player won the round.
    pub win: bool,
    /// Whether the player switched boxes after one was eliminated.
    pub changed_pick: bool,
}

/// Aggregated win counts and percentages across all played rounds.
#[derive(Debug, Clone, Copy)]
pub struct SummarizedStats {
    win_pct: f32,
    total_won: usize,
    total_played: usize,
    total_won_changed: usize,
    total_changed: usize,
    win_pct_changed: f32,
    win_pct_no_change: f32,
}

/// Collects [`GameResult`] entries over a session.
#[derive(Debug, Default)]
pub struct GameStats {
    games: Vec<GameResult>,
}

impl GameStats {
    /// Creates an empty `GameStats` tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the result of a completed game.
    pub fn add_game(&mut self, result: GameResult) {
        self.games.push(result);
    }

    /// Computes overall and per-strategy (switched vs. stayed) win statistics.
    pub fn get_summary_stats(&self) -> SummarizedStats {
        let total_played = self.games.len();
        let total_won = self.games.iter().filter(|g| g.win).count();

        let total_changed = self.games.iter().filter(|g| g.changed_pick).count();
        let total_won_changed = self
            .games
            .iter()
            .filter(|g| g.win && g.changed_pick)
            .count();

        let total_stayed = total_played - total_changed;
        let total_won_stayed = total_won - total_won_changed;

        SummarizedStats {
            win_pct: percentage(total_won, total_played),
            total_won,
            total_played,
            total_won_changed,
            total_changed,
            win_pct_changed: percentage(total_won_changed, total_changed),
            win_pct_no_change: percentage(total_won_stayed, total_stayed),
        }
    }
}

impl SummarizedStats {
    /// Formats the statistics as a colored terminal report with progress bars.
    pub fn render(&self) -> String {
        const BAR_WIDTH: usize = 20;

        let total_stayed = self.total_played.saturating_sub(self.total_changed);
        let total_won_stayed = self.total_won.saturating_sub(self.total_won_changed);
        let divider = "─".repeat(52).dimmed();

        let format_pct = |pct: f32| {
            let text = format!("{pct:5.1}%");
            if pct >= 60.0 {
                text.green().bold()
            } else if pct >= 40.0 {
                text.yellow().bold()
            } else {
                text.red().bold()
            }
        };

        let make_bar = |pct: f32, color: Color| {
            let filled = ((pct.clamp(0.0, 100.0) / 100.0) * BAR_WIDTH as f32).round() as usize;
            let empty = BAR_WIDTH.saturating_sub(filled);
            format!(
                "{}{}",
                "█".repeat(filled).color(color),
                "░".repeat(empty).dimmed()
            )
        };

        let verdict = if self.win_pct_changed > self.win_pct_no_change {
            format!(
                "Switching won by {:+.1}%",
                self.win_pct_changed - self.win_pct_no_change
            )
            .green()
            .bold()
        } else if self.win_pct_no_change > self.win_pct_changed {
            format!(
                "Staying won by {:+.1}%",
                self.win_pct_no_change - self.win_pct_changed
            )
            .magenta()
            .bold()
        } else {
            "Both strategies tied".yellow().bold()
        };

        format!(
            "\n{title}\n\
            {divider}\n\
            {overall_lbl:<14} {overall_bar}  {overall_pct}  {overall_cnt}\n\
            {divider}\n\
            {changed_lbl:<14} {changed_bar}  {changed_pct}  {changed_cnt}\n\
            {stayed_lbl:<14} {stayed_bar}  {stayed_pct}  {stayed_cnt}\n\
            {divider}\n\
            {verdict}\n",
            title = "  GAME STATISTICS".bold().bright_white(),
            overall_lbl = "Overall".bold(),
            overall_bar = make_bar(self.win_pct, Color::Cyan),
            overall_pct = format_pct(self.win_pct),
            overall_cnt = format!("({}/{})", self.total_won, self.total_played).dimmed(),
            changed_lbl = "Switched".cyan().bold(),
            changed_bar = make_bar(self.win_pct_changed, Color::Green),
            changed_pct = format_pct(self.win_pct_changed),
            changed_cnt = format!("({}/{})", self.total_won_changed, self.total_changed).dimmed(),
            stayed_lbl = "Stayed".magenta().bold(),
            stayed_bar = make_bar(self.win_pct_no_change, Color::Magenta),
            stayed_pct = format_pct(self.win_pct_no_change),
            stayed_cnt = format!("({}/{})", total_won_stayed, total_stayed).dimmed(),
        )
    }
}

/// Calculates `numerator / denominator * 100.0`, returning `0.0` when `denominator` is `0`.
fn percentage(numerator: usize, denominator: usize) -> f32 {
    if denominator == 0 {
        0.0
    } else {
        (numerator as f32 / denominator as f32) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn empty_stats_returns_zeroes() {
        let stats = GameStats::new();
        let summary = stats.get_summary_stats();

        assert_eq!(summary.total_played, 0);
        assert_eq!(summary.total_won, 0);
        assert_eq!(summary.total_changed, 0);
        assert_eq!(summary.total_won_changed, 0);
        assert!(approx_eq(summary.win_pct, 0.0));
        assert!(approx_eq(summary.win_pct_changed, 0.0));
        assert!(approx_eq(summary.win_pct_no_change, 0.0));
    }

    #[test]
    fn mixed_results_calculate_accurate_stats() {
        let mut stats = GameStats::new();
        // Switched: 2 wins, 1 loss (66.67%)
        stats.add_game(GameResult { win: true, changed_pick: true });
        stats.add_game(GameResult { win: true, changed_pick: true });
        stats.add_game(GameResult { win: false, changed_pick: true });
        // Stayed: 1 win, 1 loss (50.0%)
        stats.add_game(GameResult { win: true, changed_pick: false });
        stats.add_game(GameResult { win: false, changed_pick: false });

        let summary = stats.get_summary_stats();

        assert_eq!(summary.total_played, 5);
        assert_eq!(summary.total_won, 3);
        assert_eq!(summary.total_changed, 3);
        assert_eq!(summary.total_won_changed, 2);
        assert!(approx_eq(summary.win_pct, 60.0));
        assert!(approx_eq(summary.win_pct_changed, 200.0 / 3.0));
        assert!(approx_eq(summary.win_pct_no_change, 50.0));
    }

    #[test]
    fn render_displays_correct_verdict() {
        let mut switch_wins = GameStats::new();
        switch_wins.add_game(GameResult { win: true, changed_pick: true });
        switch_wins.add_game(GameResult { win: false, changed_pick: false });
        assert!(switch_wins.get_summary_stats().render().contains("Switching won by"));

        let mut stay_wins = GameStats::new();
        stay_wins.add_game(GameResult { win: false, changed_pick: true });
        stay_wins.add_game(GameResult { win: true, changed_pick: false });
        assert!(stay_wins.get_summary_stats().render().contains("Staying won by"));

        let mut tied = GameStats::new();
        tied.add_game(GameResult { win: true, changed_pick: true });
        tied.add_game(GameResult { win: true, changed_pick: false });
        assert!(tied.get_summary_stats().render().contains("Both strategies tied"));
    }

    #[test]
    fn percentage_handles_zero_and_normal_values() {
        assert!(approx_eq(percentage(0, 0), 0.0));
        assert!(approx_eq(percentage(5, 0), 0.0));
        assert!(approx_eq(percentage(1, 4), 25.0));
        assert!(approx_eq(percentage(3, 3), 100.0));
    }
}