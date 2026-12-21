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
        let c = rand::random_range(0..num_vals - 1);
        let l = num_vals - 1;
        let values: Vec<Option<i32>> = (0..l)
            .map(|i| if i == c { Some(1) } else { None })
            .collect();

        Self {
            box_values: values,
            chosen_index: None,
            active_indices: (0..l).collect(),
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
