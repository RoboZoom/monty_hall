use colored::Colorize;

pub struct GameResult {
    pub win: bool,
    pub changed_pick: bool,
}

pub struct SummarizedStats {
    win_pct: f32,
    total_won: usize,
    total_played: usize,
    total_won_changed: usize,
    total_changed: usize,
    win_pct_changed: f32,
    win_pct_no_change: f32,
}

pub struct GameStats {
    total_games: Vec<GameResult>,
}

impl GameStats {
    pub fn new() -> Self {
        let v: Vec<GameResult> = Vec::new();
        GameStats { total_games: v }
    }

    pub fn add_game(mut self, new_game: GameResult) -> Self {
        self.total_games.push(new_game);
        self
    }

    pub fn get_summary_stats(&self) -> SummarizedStats {
        let wins = self.total_games.iter().filter(|g| g.win).count();
        let total_games = self.total_games.len();
        let win_pct: f32 = if total_games == 0 {
            0.0
        } else {
            (wins as f32 / total_games as f32) * 100.0
        };

        let total_won_changed: usize = self
            .total_games
            .iter()
            .filter(|g| g.win && g.changed_pick)
            .count();
        let total_changed: usize = self.total_games.iter().filter(|g| g.changed_pick).count();
        let win_pct_changed: f32 = if total_changed == 0 {
            0.0
        } else {
            (total_won_changed as f32 / total_changed as f32) * 100.0
        };

        let total_won_not_changed = wins - total_won_changed;
        let total_not_changed = total_games - total_changed;
        let win_pct_not_changed: f32 = if total_not_changed == 0 {
            0.0
        } else {
            (total_won_not_changed as f32 / total_not_changed as f32) * 100.0
        };

        SummarizedStats {
            win_pct,
            total_won: wins,
            total_played: total_games,
            total_won_changed,
            total_changed,
            win_pct_changed,
            win_pct_no_change: win_pct_not_changed,
        }
    }

    pub fn render(self) -> () {}
}

impl SummarizedStats {
    pub fn render(&self) -> String {
        let total_stayed = self.total_played.saturating_sub(self.total_changed);
        let total_won_stayed = self.total_won.saturating_sub(self.total_won_changed);

        let bar_width: usize = 20;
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

        let make_bar = |pct: f32, color: &str| {
            let filled = ((pct.clamp(0.0, 100.0) / 100.0) * bar_width as f32).round() as usize;
            let empty: usize = bar_width.saturating_sub(filled);
            let filled_str = "█".repeat(filled);
            let empty_str = "░".repeat(empty).dimmed();

            match color {
                "green" => format!("{}{}", filled_str.green(), empty_str),
                "cyan" => format!("{}{}", filled_str.cyan(), empty_str),
                _ => format!("{}{}", filled_str.magenta(), empty_str),
            }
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

        let output: String = format!(
            "\n{title}\n\
            {divider}\n\
            {overall_lbl:<14} {overall_bar}  {overall_pct}  {overall_cnt}\n\
            {divider}\n\
            {changed_lbl:<14} {changed_bar}  {changed_pct}  {changed_cnt}\n\
            {stayed_lbl:<14} {stayed_bar}  {stayed_pct}  {stayed_cnt}\n\
            {divider}\n\
            {verdict}\n",
            title = "  GAME STATISTICS".bold().bright_white(),
            divider = divider,
            overall_lbl = "Overall".bold(),
            overall_bar = make_bar(self.win_pct, "cyan"),
            overall_pct = format_pct(self.win_pct),
            overall_cnt = format!("({}/{})", self.total_won, self.total_played).dimmed(),
            changed_lbl = "Switched".cyan().bold(),
            changed_bar = make_bar(self.win_pct_changed, "green"),
            changed_pct = format_pct(self.win_pct_changed),
            changed_cnt = format!("({}/{})", self.total_won_changed, self.total_changed).dimmed(),
            stayed_lbl = "Stayed".magenta().bold(),
            stayed_bar = make_bar(self.win_pct_no_change, "magenta"),
            stayed_pct = format_pct(self.win_pct_no_change),
            stayed_cnt = format!("({}/{})", total_won_stayed, total_stayed).dimmed(),
            verdict = verdict,
        );

        output
    }
}
