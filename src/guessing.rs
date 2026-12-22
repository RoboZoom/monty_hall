use colored::Colorize;

pub struct GuessingGame {
    box_values: Vec<Option<i32>>,
    chosen_index: Option<usize>,
    active_indices: Vec<usize>,
}

impl GuessingGame {
    pub fn new(num_vals: usize) -> Self {
        if num_vals > 10 {
            panic!("Error: Cannot create a guessing game with more than 10 boxes!");
        }
        let c = rand::random_range(0..num_vals);
        let values: Vec<Option<i32>> = (0..num_vals)
            .map(|i| if i == c { Some(1) } else { None })
            .collect();

        Self {
            box_values: values,
            chosen_index: None,
            active_indices: (0..num_vals).collect(),
        }
    }

    pub fn choose_and_eliminate(mut self, index: usize) -> Self {
        let l: usize = self.box_values.len();
        if index >= l {
            panic!("Choice index is out of bounds");
        }

        self.chosen_index = Some(index);

        // Collect active indices that are not `index` and have a `None` value
        let candidates: Vec<usize> = self
            .active_indices
            .iter()
            .copied()
            .filter(|&i| i != index && self.box_values[i].is_none())
            .collect();

        // Randomly pick one candidate to deactivate
        if !candidates.is_empty() {
            let to_remove = candidates[rand::random_range(0..candidates.len())];
            self.active_indices.retain(|&i| i != to_remove);
        }

        self
    }

    pub fn choose_and_evaluate(mut self, index: usize) -> bool {
        match self.box_values[index] {
            Some(_x) => true,
            None => false,
        }
    }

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
        self.box_values[final_index].is_some()
    }

    pub fn render_reveal(&self) -> String {
        let mut rows = [
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];

        for idx in 0..self.box_values.len() {
            let is_chosen = self.chosen_index == Some(idx);
            let is_prize = self.box_values[idx].is_some();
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
                let b = border_color("║");
                let box_edge = |s: &str| {
                    if is_prize { s.bright_yellow() } else { s.red() }
                };

                rows[0].push_str(&format!("{} ", border_color("╔═════╗")));
                rows[1].push_str(&format!("{b}{}{b} ", box_edge("┌───┐")));
                rows[2].push_str(&format!(
                    "{b}{}{symbol}{}{b} ",
                    box_edge("│"),
                    box_edge("│")
                ));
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
                rows[5].push_str(&format!(
                    "{}",
                    format!("{:^7} ", "PRIZE").bright_yellow().bold()
                ));
            } else {
                let edge = if is_active {
                    |s: &str| s.cyan()
                } else {
                    |s: &str| s.dimmed()
                };
                rows[0].push_str("        ");
                rows[1].push_str(&format!(" {}  ", edge("┌───┐")));
                rows[2].push_str(&format!(" {}{symbol}{}  ", edge("│"), edge("│")));
                rows[3].push_str(&format!(" {}  ", edge("└───┘")));
                rows[4].push_str("        ");
                rows[5].push_str(&format!("{}", format!("{:^7} ", idx).dimmed()));
            }
        }

        rows.join("\n")
    }

    pub fn render(&self) -> String {
        let mut rows = [
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];

        for &idx in &self.active_indices {
            let is_chosen = self.chosen_index == Some(idx);
            let num = format!("{:^3}", idx);

            if is_chosen {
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
}
