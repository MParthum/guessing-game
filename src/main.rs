use rand::random_range;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use colored::Colorize;
use console::Term;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct DifficultyLevel {
    max_number: u32,
    max_attempts: u32,
    max_time_seconds: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct ThemeConfig {
    banner: String,
    rules: String,
    success: String,
    warning: String,
    error: String,
    info: String,
    highlight: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct GameConfig {
    easy: DifficultyLevel,
    medium: DifficultyLevel,
    hard: DifficultyLevel,
    theme: ThemeConfig,
}

impl Default for GameConfig {
    fn default() -> Self {
        GameConfig {
            easy: DifficultyLevel { max_number: 10, max_attempts: 3, max_time_seconds: 30 },
            medium: DifficultyLevel { max_number: 50, max_attempts: 6, max_time_seconds: 30 },
            hard: DifficultyLevel { max_number: 100, max_attempts: 10, max_time_seconds: 30 },
            theme: ThemeConfig {
                banner: "cyan".to_string(),
                rules: "yellow".to_string(),
                success: "green".to_string(),
                warning: "yellow".to_string(),
                error: "red".to_string(),
                info: "cyan".to_string(),
                highlight: "green".to_string(),
            },
        }
    }
}

impl GameConfig {
    fn load_or_create(path: &str) -> Self {
        if let Ok(data) = fs::read_to_string(path) {
            if let Ok(config) = serde_json::from_str(&data) {
                return config;
            }
        }
        let config = GameConfig::default();
        if let Ok(json) = serde_json::to_string_pretty(&config) {
            let _ = fs::write(path, json);
        }
        config
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct ScoreEntry {
    name: String,
    difficulty: String,
    max_number: u32,
    max_attempts: u32,
    max_time_seconds: u32,
    max_score: u32,
    score: u32,
    attempts: u32,
    time_seconds: u32,
}

struct Scoreboard {
    entries: Vec<ScoreEntry>,
    file_path: String,
}

impl Scoreboard {
    fn new(file_path: &str) -> Self {
        let entries = if let Ok(data) = fs::read_to_string(file_path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Vec::new()
        };
        Scoreboard {
            entries,
            file_path: file_path.to_string(),
        }
    }

    fn add_score(&mut self, entry: ScoreEntry) {
        self.entries.push(entry);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        let json = serde_json::to_string_pretty(&self.entries).unwrap_or_default();
        let _ = fs::write(&self.file_path, json);
    }

    fn display(&self, current_entry: Option<&ScoreEntry>, theme: &ThemeConfig) {
        let term = Term::stdout();
        term.clear_screen().unwrap_or_default();

        let info_color = theme.info.as_str();

        println!("\n{}", format!("{:=^85}", " SCOREBOARD ").color(info_color).bold());
        println!("{}", format!("{:<4} {:<12} {:<10} {:<18} {:<9} {:<8} {:<4} {:<7}", 
            "Rank", "Name", "Difficulty", "Params(R/A/T)", "MaxScore", "Score", "Att", "Time(s)").color(info_color));
        println!("{}", "-".repeat(85).color(info_color));

        for (i, entry) in self.entries.iter().take(10).enumerate() {
            self.print_entry(i + 1, entry, current_entry, theme);
        }

        if let Some(current) = current_entry {
            if let Some(rank) = self.entries.iter().position(|e| {
                e.name == current.name && e.score == current.score && e.time_seconds == current.time_seconds && e.difficulty == current.difficulty
            }) {
                if rank >= 10 {
                    println!("{}", "...".color(info_color));
                    let start = rank.saturating_sub(5);
                    let end = (rank + 6).min(self.entries.len());
                    
                    for i in start..end {
                        if i < 10 { continue; }
                        self.print_entry(i + 1, &self.entries[i], Some(current), theme);
                    }
                }
            }
        }
        println!("{}\n", format!("{:=^85}", "").color(info_color).bold());
    }

    fn print_entry(&self, rank: usize, entry: &ScoreEntry, current: Option<&ScoreEntry>, theme: &ThemeConfig) {
        let is_current = if let Some(curr) = current {
            entry.name == curr.name && entry.score == curr.score && entry.time_seconds == curr.time_seconds && entry.difficulty == curr.difficulty
        } else {
            false
        };

        let params = format!("1-{}/{}a/{}s", entry.max_number, entry.max_attempts, entry.max_time_seconds);
        
        let row = format!("{:<4} {:<12} {:<10} {:<18} {:<9} {:<8} {:<4} {:<7}", 
            rank, entry.name, entry.difficulty, params, entry.max_score, entry.score, entry.attempts, entry.time_seconds);

        if is_current {
            println!("{} {}", row.color(theme.highlight.as_str()).bold(), ">>".color(theme.highlight.as_str()).bold());
        } else {
            println!("{}", row);
        }
    }
}

fn draw_health_bar(attempts: u32, max_attempts: u32, theme: &ThemeConfig) -> String {
    let remaining = max_attempts.saturating_sub(attempts);
    let used = attempts;
    format!("{}{}", "█".repeat(remaining as usize).color(theme.success.as_str()), "░".repeat(used as usize).color(theme.error.as_str()))
}

fn main() {
    let mut scoreboard = Scoreboard::new("scoreboard.json");
    let config = GameConfig::load_or_create("config.json");
    let term = Term::stdout();

    let banner_color = config.theme.banner.as_str();
    let rules_color = config.theme.rules.as_str();
    let success_color = config.theme.success.as_str();
    let warning_color = config.theme.warning.as_str();
    let error_color = config.theme.error.as_str();
    let info_color = config.theme.info.as_str();

    loop {
        term.clear_screen().unwrap_or_default();

        println!("{}", r#"
  _   _                 _                  _____                     _               
 | \ | |               | |                / ____|                   (_)              
 |  \| |_   _ _ __ ___ | |__   ___ _ __  | |  __ _   _  ___  ___ ___ _ _ __   __ _   
 | . ` | | | | '_ ` _ \| '_ \ / _ \ '__| | | |_ | | | |/ _ \/ __/ __| | '_ \ / _` |  
 | |\  | |_| | | | | | | |_) |  __/ |    | |__| | |_| |  __/\__ \__ \ | | | | (_| |  
 |_| \_|\__,_|_| |_| |_|_.__/ \___|_|     \_____|\__,_|\___||___/___/_|_| |_|\__, |  
                                                                              __/ |  
                                                                             |___/   
                              ____                      
                             / ___| __ _ _ __ ___   ___ 
                            | |  _ / _` | '_ ` _ \ / _ \
                            | |_| | (_| | | | | | |  __/
                             \____|\__,_|_| |_| |_|\___|
"#.color(banner_color).bold());

        println!("{}", format!("{:=^85}", " RULES ").color(rules_color).bold());
        println!("{}", " 1. Choose a difficulty level.".color(rules_color));
        println!("{}", " 2. Guess the randomly generated number within the range.".color(rules_color));
        println!("{}", " 3. You have a limited number of attempts based on your difficulty.".color(rules_color));
        println!("{}", " 4. Scoring is based on speed and fewer attempts.".color(rules_color));
        println!("{}", " 5. If you exceed the time limit for your difficulty, your score will be 0.".color(rules_color));
        println!("{}\n", format!("{:=^85}", "").color(rules_color).bold());

        let difficulty_options = vec![
            format!("Easy   (1 to {:>3}, {:>2} attempts, {:>2}s)", config.easy.max_number, config.easy.max_attempts, config.easy.max_time_seconds),
            format!("Medium (1 to {:>3}, {:>2} attempts, {:>2}s)", config.medium.max_number, config.medium.max_attempts, config.medium.max_time_seconds),
            format!("Hard   (1 to {:>3}, {:>2} attempts, {:>2}s)", config.hard.max_number, config.hard.max_attempts, config.hard.max_time_seconds),
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select Difficulty")
            .default(1)
            .items(&difficulty_options)
            .interact()
            .unwrap();

        let (max_num, max_attempts, max_time_seconds, difficulty_name) = match selection {
            0 => (config.easy.max_number, config.easy.max_attempts, config.easy.max_time_seconds, "Easy"),
            1 => (config.medium.max_number, config.medium.max_attempts, config.medium.max_time_seconds, "Medium"),
            _ => (config.hard.max_number, config.hard.max_attempts, config.hard.max_time_seconds, "Hard"),
        };

        term.clear_screen().unwrap_or_default();
        let secret_number = random_range(1..=max_num);
        let mut attempts = 0;
        let mut won = false;

        println!("\n{} A new secret number between 1 and {} has been chosen!\n", 
            format!("[{}]", difficulty_name).color(info_color).bold(), 
            max_num.to_string().color(info_color).bold()
        );
        
        let _ : String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Press Enter to start the round...")
            .allow_empty(true)
            .interact_text()
            .unwrap_or_default();

        println!();
        for i in (1..=3).rev() {
            println!("{}", format!("{}...", i).color(warning_color).bold());
            thread::sleep(Duration::from_secs(1));
        }
        println!("{}\n", "Go!".color(success_color).bold());

        let start_time = Instant::now();

        while attempts < max_attempts {
            let bar = draw_health_bar(attempts, max_attempts, &config.theme);
            let prompt_text = format!("{} Attempt {}/{}", bar, attempts + 1, max_attempts);

            let guess: u32 = Input::with_theme(&ColorfulTheme::default())
                .with_prompt(prompt_text)
                .interact_text()
                .unwrap_or(0);

            attempts += 1;

            match guess.cmp(&secret_number) {
                Ordering::Less => println!("{}\n", "Too small!".color(warning_color)),
                Ordering::Greater => println!("{}\n", "Too big!".color(error_color)),
                Ordering::Equal => {
                    let elapsed = start_time.elapsed().as_secs();
                    println!("\n{} You guessed it in {} attempts and {} seconds!", 
                        "Congratulations!".color(success_color).bold(), attempts, elapsed);
                    won = true;

                    let score = if elapsed > max_time_seconds as u64 {
                        println!("{}", format!("Time limit exceeded ({} seconds). Score is 0.", max_time_seconds).color(error_color).bold());
                        0
                    } else {
                        ((max_attempts + 1 - attempts) * 500) + (max_time_seconds - elapsed as u32) * 2
                    };

                    println!("Your Score: {}\n", score.to_string().color(info_color).bold());

                    if score > 0 {
                        if Confirm::with_theme(&ColorfulTheme::default())
                            .with_prompt("Would you like to add your score to the scoreboard?")
                            .default(true)
                            .interact()
                            .unwrap_or(false) 
                        {
                            let name: String = Input::with_theme(&ColorfulTheme::default())
                                .with_prompt("Enter your name")
                                .interact_text()
                                .unwrap_or_default();

                            let max_score_possible = (max_attempts * 500) + (max_time_seconds * 2);

                            let entry = ScoreEntry {
                                name: name.trim().to_string(),
                                difficulty: difficulty_name.to_string(),
                                max_number: max_num,
                                max_attempts,
                                max_time_seconds,
                                max_score: max_score_possible,
                                score,
                                attempts,
                                time_seconds: elapsed as u32,
                            };
                            scoreboard.add_score(entry.clone());
                            scoreboard.display(Some(&entry), &config.theme);
                        }
                    }
                    break;
                }
            }
        }

        if !won {
            println!("{}", format!("Game over! The secret number was {}.", secret_number).color(error_color).bold());
        }

        if !Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Play again?")
            .default(false)
            .interact()
            .unwrap_or(false)
        {
            println!("{}", "Thanks for playing!".color(info_color).bold());
            break;
        }
    }
}
