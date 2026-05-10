use rand::random_range;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Row, Table, TableState, Gauge},
    Frame, Terminal,
};

// Catppuccin Mocha Palette
const MOCHA_BASE: Color = Color::Rgb(30, 30, 46);
const MOCHA_MANTLE: Color = Color::Rgb(24, 24, 37);
const MOCHA_TEXT: Color = Color::Rgb(205, 214, 244);
const MOCHA_MAUVE: Color = Color::Rgb(203, 166, 247);
const MOCHA_PINK: Color = Color::Rgb(245, 194, 231);
const MOCHA_RED: Color = Color::Rgb(243, 139, 168);
const MOCHA_PEACH: Color = Color::Rgb(250, 179, 135);
const MOCHA_YELLOW: Color = Color::Rgb(249, 226, 175);
const MOCHA_GREEN: Color = Color::Rgb(166, 227, 161);
const MOCHA_TEAL: Color = Color::Rgb(148, 226, 213);
const MOCHA_BLUE: Color = Color::Rgb(137, 180, 250);
const MOCHA_SAPPHIRE: Color = Color::Rgb(116, 199, 236);
const MOCHA_SURFACE0: Color = Color::Rgb(49, 50, 68);
const MOCHA_SURFACE1: Color = Color::Rgb(69, 71, 90);
const MOCHA_SURFACE2: Color = Color::Rgb(88, 91, 112);
const MOCHA_SUBTEXT0: Color = Color::Rgb(166, 173, 200);

#[derive(Serialize, Deserialize, Debug, Clone)]
struct DifficultyLevel {
    max_number: u32,
    max_attempts: u32,
    max_time_seconds: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct GameConfig {
    easy: DifficultyLevel,
    medium: DifficultyLevel,
    hard: DifficultyLevel,
}

impl Default for GameConfig {
    fn default() -> Self {
        GameConfig {
            easy: DifficultyLevel { max_number: 10, max_attempts: 3, max_time_seconds: 30 },
            medium: DifficultyLevel { max_number: 50, max_attempts: 6, max_time_seconds: 30 },
            hard: DifficultyLevel { max_number: 100, max_attempts: 10, max_time_seconds: 30 },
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

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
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
}

#[derive(PartialEq)]
enum Screen {
    MainMenu,
    DifficultySelect,
    Countdown(u8, Instant),
    Playing,
    GameOver(bool), // won
    HighscoreInput,
    NinaEasterEgg,
    Scoreboard,
}

struct App {
    config: GameConfig,
    scoreboard: Scoreboard,
    current_screen: Screen,
    
    // Game state
    difficulty_name: String,
    max_num: u32,
    max_attempts: u32,
    max_time_seconds: u32,
    secret_number: u32,
    attempts: u32,
    low_bound: u32,
    high_bound: u32,
    start_time: Option<Instant>,
    guess_input: String,
    feedback: String,
    last_score: Option<ScoreEntry>,
    
    // UI state
    list_state: ListState,
    table_state: TableState,
}

impl App {
    fn new() -> Self {
        let config = GameConfig::load_or_create("config.json");
        let scoreboard = Scoreboard::new("scoreboard.json");
        App {
            config,
            scoreboard,
            current_screen: Screen::MainMenu,
            difficulty_name: String::new(),
            max_num: 0,
            max_attempts: 0,
            max_time_seconds: 0,
            secret_number: 0,
            attempts: 0,
            low_bound: 1,
            high_bound: 100,
            start_time: None,
            guess_input: String::new(),
            feedback: String::new(),
            last_score: None,
            list_state: ListState::default(),
            table_state: TableState::default(),
        }
    }

    fn start_game(&mut self, diff: &str) {
        let level = match diff {
            "Easy" => &self.config.easy,
            "Medium" => &self.config.medium,
            _ => &self.config.hard,
        };
        self.difficulty_name = diff.to_string();
        self.max_num = level.max_number;
        self.max_attempts = level.max_attempts;
        self.max_time_seconds = level.max_time_seconds;
        self.secret_number = random_range(1..=self.max_num);
        self.attempts = 0;
        self.low_bound = 1;
        self.high_bound = self.max_num;
        self.guess_input.clear();
        self.feedback.clear();
        self.current_screen = Screen::Countdown(3, Instant::now());
    }

    fn submit_guess(&mut self) {
        if let Ok(guess) = self.guess_input.parse::<u32>() {
            self.attempts += 1;
            match guess.cmp(&self.secret_number) {
                Ordering::Less => {
                    self.feedback = format!("{} is Too small! ↑", guess);
                    if guess >= self.low_bound {
                        self.low_bound = guess + 1;
                    }
                },
                Ordering::Greater => {
                    self.feedback = format!("{} is Too big! ↓", guess);
                    if guess <= self.high_bound {
                        self.high_bound = guess - 1;
                    }
                },
                Ordering::Equal => {
                    let elapsed = self.start_time.unwrap().elapsed().as_secs();
                    if elapsed > self.max_time_seconds as u64 {
                        self.current_screen = Screen::GameOver(false);
                        self.feedback = format!("Correct, but too slow! ({}s)", elapsed);
                    } else {
                        let max_score = (self.max_attempts * 500) + (self.max_time_seconds * 2);
                        let score = ((self.max_attempts + 1 - self.attempts) * 500) + (self.max_time_seconds - elapsed as u32) * 2;
                        self.last_score = Some(ScoreEntry {
                            name: String::new(),
                            difficulty: self.difficulty_name.clone(),
                            max_number: self.max_num,
                            max_attempts: self.max_attempts,
                            max_time_seconds: self.max_time_seconds,
                            max_score,
                            score,
                            attempts: self.attempts,
                            time_seconds: elapsed as u32,
                        });
                        self.current_screen = Screen::HighscoreInput;
                        self.guess_input.clear();
                    }
                }
            }
            if self.attempts >= self.max_attempts && !matches!(self.current_screen, Screen::HighscoreInput) {
                self.current_screen = Screen::GameOver(false);
                self.feedback = format!("Out of attempts! It was {}.", self.secret_number);
            }
            self.guess_input.clear();
        }
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let app = App::new();
    let res = run_app(&mut terminal, app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> 
where 
    io::Error: From<B::Error> 
{
    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if let Screen::Countdown(n, start) = app.current_screen {
            if start.elapsed() >= Duration::from_secs(1) {
                if n > 1 {
                    app.current_screen = Screen::Countdown(n - 1, Instant::now());
                } else {
                    app.current_screen = Screen::Playing;
                    app.start_time = Some(Instant::now());
                }
            }
        }

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match app.current_screen {
                        Screen::MainMenu => match key.code {
                            KeyCode::Char('p') | KeyCode::Char('P') => {
                                app.current_screen = Screen::DifficultySelect;
                                app.list_state.select(Some(0));
                            }
                            KeyCode::Char('s') | KeyCode::Char('S') => {
                                app.current_screen = Screen::Scoreboard;
                                app.table_state.select(Some(0));
                            }
                            KeyCode::Char('q') | KeyCode::Char('Q') => return Ok(()),
                            _ => {}
                        },
                        Screen::DifficultySelect => match key.code {
                            KeyCode::Up => {
                                let i = match app.list_state.selected() {
                                    Some(i) => if i == 0 { 2 } else { i - 1 },
                                    None => 0,
                                };
                                app.list_state.select(Some(i));
                            }
                            KeyCode::Down => {
                                let i = match app.list_state.selected() {
                                    Some(i) => if i >= 2 { 0 } else { i + 1 },
                                    None => 0,
                                };
                                app.list_state.select(Some(i));
                            }
                            KeyCode::Enter => {
                                let diff = match app.list_state.selected().unwrap_or(0) {
                                    0 => "Easy",
                                    1 => "Medium",
                                    _ => "Hard",
                                };
                                app.start_game(diff);
                            }
                            KeyCode::Esc => app.current_screen = Screen::MainMenu,
                            _ => {}
                        },
                        Screen::Playing => match key.code {
                            KeyCode::Char(c) if c.is_digit(10) => {
                                if app.guess_input.len() < 3 {
                                    app.guess_input.push(c);
                                }
                            }
                            KeyCode::Backspace => {
                                app.guess_input.pop();
                            }
                            KeyCode::Enter => {
                                if !app.guess_input.is_empty() {
                                    app.submit_guess();
                                }
                            }
                            KeyCode::Esc => app.current_screen = Screen::MainMenu,
                            _ => {}
                        },
                        Screen::GameOver(_) => match key.code {
                            KeyCode::Char('r') | KeyCode::Char('R') | KeyCode::Enter => app.current_screen = Screen::MainMenu,
                            _ => {}
                        },
                        Screen::HighscoreInput => match key.code {
                            KeyCode::Char(c) => {
                                if app.guess_input.len() < 12 {
                                    app.guess_input.push(c);
                                }
                            }
                            KeyCode::Backspace => {
                                app.guess_input.pop();
                            }
                            KeyCode::Enter => {
                                if !app.guess_input.is_empty() {
                                    if app.guess_input.to_lowercase() == "nina" {
                                        app.current_screen = Screen::NinaEasterEgg;
                                    } else if let Some(mut score) = app.last_score.take() {
                                        score.name = app.guess_input.clone();
                                        app.scoreboard.add_score(score.clone());
                                        app.current_screen = Screen::Scoreboard;
                                        app.table_state.select(app.scoreboard.entries.iter().position(|e| e == &score));
                                    }
                                }
                            }
                            _ => {}
                        },
                        Screen::NinaEasterEgg => match key.code {
                            KeyCode::Enter => {
                                if let Some(mut score) = app.last_score.take() {
                                    score.name = app.guess_input.clone();
                                    app.scoreboard.add_score(score.clone());
                                    app.current_screen = Screen::Scoreboard;
                                    app.table_state.select(app.scoreboard.entries.iter().position(|e| e == &score));
                                }
                            }
                            _ => {}
                        },
                        Screen::Scoreboard => match key.code {
                            KeyCode::Up => {
                                if !app.scoreboard.entries.is_empty() {
                                    let i = match app.table_state.selected() {
                                        Some(i) => if i == 0 { app.scoreboard.entries.len() - 1 } else { i - 1 },
                                        None => 0,
                                    };
                                    app.table_state.select(Some(i));
                                }
                            }
                            KeyCode::Down => {
                                if !app.scoreboard.entries.is_empty() {
                                    let i = match app.table_state.selected() {
                                        Some(i) => if i >= app.scoreboard.entries.len() - 1 { 0 } else { i + 1 },
                                        None => 0,
                                    };
                                    app.table_state.select(Some(i));
                                }
                            }
                            KeyCode::Esc | KeyCode::Enter => app.current_screen = Screen::MainMenu,
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
        }
    }
}

fn ui(f: &mut Frame, app: &mut App) {
    let size = f.area();
    
    // Base Background
    f.render_widget(Block::default().bg(MOCHA_BASE), size);

    match app.current_screen {
        Screen::MainMenu => draw_main_menu(f, size),
        Screen::DifficultySelect => draw_difficulty_select(f, size, app),
        Screen::Countdown(n, _) => draw_countdown(f, size, n),
        Screen::Playing => draw_playing(f, size, app),
        Screen::GameOver(won) => draw_game_over(f, size, app, won),
        Screen::HighscoreInput => draw_highscore_input(f, size, app),
        Screen::NinaEasterEgg => draw_nina_easter_egg(f, size),
        Screen::Scoreboard => draw_scoreboard(f, size, app),
    }
}

fn draw_main_menu(f: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(15), // Top margin
            Constraint::Length(12),     // Banner
            Constraint::Length(10),     // Menu box
            Constraint::Min(0),         // Bottom margin
        ])
        .split(area);

    let banner = r#"
  _   _                 _                  _____                     _               
 | \ | |               | |                / ____|                   (_)              
 |  \| |_   _ _ __ ___ | |__   ___ _ __  | |  __ _   _  ___  ___ ___ _ _ __   __ _   
 | . ` | | | | '_ ` _ \| '_ \ / _ \ '__| | | |_ | | | |/ _ \/ __/ __| | '_ \ / _` |  
 | |\  | |_| | | | | | | |_) |  __/ |    | |__| | |_| |  __/\__ \__ \ | | | | (_| |  
 |_| \_|\__,_|_| |_| |_|_.__/ \___|_|     \_____|\__,_|\___||___/___/_|_| |_|\__, |  
                                                                              __/ |  
                                                                             |___/   
"#;
    let banner_para = Paragraph::new(banner)
        .alignment(Alignment::Center)
        .fg(MOCHA_MAUVE);
    f.render_widget(banner_para, chunks[1]);

    let content = Text::from(vec![
        Line::from("Welcome to the Number Guessing Game!".bold().fg(MOCHA_TEXT)),
        Line::from(""),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("P", Style::default().fg(MOCHA_GREEN).add_modifier(Modifier::BOLD)),
            Span::raw(" to Play"),
        ]),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("S", Style::default().fg(MOCHA_BLUE).add_modifier(Modifier::BOLD)),
            Span::raw(" for Scoreboard"),
        ]),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("Q", Style::default().fg(MOCHA_RED).add_modifier(Modifier::BOLD)),
            Span::raw(" to Quit"),
        ]),
    ]);

    let main_block = Paragraph::new(content)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(MOCHA_SURFACE2)).bg(MOCHA_MANTLE));
    
    let menu_area = centered_rect(50, 100, chunks[2]);
    f.render_widget(main_block, menu_area);
}

fn draw_difficulty_select(f: &mut Frame, area: Rect, app: &mut App) {
    let items = [
        ListItem::new(format!("Easy   (1-{}, {} attempts, {}s)", app.config.easy.max_number, app.config.easy.max_attempts, app.config.easy.max_time_seconds)),
        ListItem::new(format!("Medium (1-{}, {} attempts, {}s)", app.config.medium.max_number, app.config.medium.max_attempts, app.config.medium.max_time_seconds)),
        ListItem::new(format!("Hard   (1-{}, {} attempts, {}s)", app.config.hard.max_number, app.config.hard.max_attempts, app.config.hard.max_time_seconds)),
    ];

    let list = List::new(items)
        .block(Block::default().title(" Select Difficulty ").borders(Borders::ALL).border_style(Style::default().fg(MOCHA_BLUE)).bg(MOCHA_MANTLE))
        .highlight_style(Style::default().bg(MOCHA_SURFACE1).fg(MOCHA_SAPPHIRE).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");

    let area = centered_rect(50, 30, area);
    f.render_stateful_widget(list, area, &mut app.list_state);
}

fn draw_countdown(f: &mut Frame, area: Rect, n: u8) {
    let text = if n > 0 { n.to_string() } else { "GO!".to_string() };
    
    let big_text = if n > 0 {
        get_big_text(&text)
    } else {
        r#"
  ████   ████  ██
 ██     █    █ ██
 ██ ███ █    █ ██
 ██   █ █    █   
  ████   ████  ██
"#.to_string()
    };

    let color = match n {
        3 => MOCHA_RED,
        2 => MOCHA_PEACH,
        1 => MOCHA_YELLOW,
        _ => MOCHA_GREEN,
    };
    
    let para = Paragraph::new(big_text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(color).add_modifier(Modifier::BOLD));
    
    let area = centered_rect(40, 30, area);
    f.render_widget(para, area);
}

fn draw_playing(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Info
            Constraint::Length(3),  // Progress Gauge
            Constraint::Length(3),  // Range visual
            Constraint::Length(7),  // Large Input
            Constraint::Min(0),     // Large Feedback/Arrows
        ])
        .split(centered_rect(80, 80, area));

    let info = Paragraph::new(format!("Difficulty: {} | Range: 1-{}", app.difficulty_name, app.max_num))
        .alignment(Alignment::Center)
        .fg(MOCHA_SAPPHIRE);
    f.render_widget(info, chunks[0]);

    let ratio = if app.max_attempts > 0 {
        (app.max_attempts - app.attempts) as f64 / app.max_attempts as f64
    } else {
        0.0
    };
    let gauge = Gauge::default()
        .block(Block::default().title(" Guesses Remaining ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(if ratio > 0.5 { MOCHA_GREEN } else if ratio > 0.2 { MOCHA_YELLOW } else { MOCHA_RED }).bg(MOCHA_SURFACE0))
        .ratio(ratio)
        .label(format!("{}/{}", app.max_attempts - app.attempts, app.max_attempts));
    f.render_widget(gauge, chunks[1]);

    // Range Visual Indicator
    let range_text = format!("Possible Range: [ {} ... ? ... {} ]", app.low_bound, app.high_bound);
    let range_para = Paragraph::new(range_text)
        .alignment(Alignment::Center)
        .fg(MOCHA_PEACH)
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(MOCHA_SURFACE1)));
    f.render_widget(range_para, chunks[2]);

    // Large Block Input Rendering
    let big_input = get_big_text(&app.guess_input);
    let input_block = Paragraph::new(big_input)
        .alignment(Alignment::Center)
        .block(Block::default().title(" YOUR GUESS ").borders(Borders::ALL).border_style(Style::default().fg(MOCHA_PINK)).bg(MOCHA_MANTLE));
    f.render_widget(input_block, chunks[3]);

    // Large Hints with Big Arrows
    if !app.feedback.is_empty() {
        let (hint_text, is_small) = if app.feedback.contains("small") {
            (get_big_up_arrow(), true)
        } else {
            (get_big_down_arrow(), false)
        };

        let color = if is_small { MOCHA_YELLOW } else { MOCHA_RED };
        let msg = if is_small { "GO HIGHER!" } else { "GO LOWER!" };

        let hint_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ])
            .split(chunks[4]);

        let arrow_para = Paragraph::new(hint_text)
            .alignment(Alignment::Center)
            .style(Style::default().fg(color).add_modifier(Modifier::BOLD));
        f.render_widget(arrow_para, hint_layout[0]);

        let msg_para = Paragraph::new(format!("\n\n{}", msg))
            .alignment(Alignment::Left)
            .style(Style::default().fg(color).add_modifier(Modifier::BOLD));
        f.render_widget(msg_para, hint_layout[1]);
    }
}

fn get_big_up_arrow() -> String {
    r#"
      / \      
     /   \     
    /     \    
   /       \   
  /_________\  
      | |      
      | |      
"#.to_string()
}

fn get_big_down_arrow() -> String {
    r#"
      | |      
      | |      
  ___________  
  \         /  
   \       /   
    \     /    
     \   /     
      \ /      
"#.to_string()
}

fn get_big_text(input: &str) -> String {
    if input.is_empty() {
        return "\n  _".to_string();
    }

    let mut lines = vec!["".to_string(); 5];
    for c in input.chars() {
        let digit_lines = match c {
            '0' => vec!["███", "█ █", "█ █", "█ █", "███"],
            '1' => vec!["  █", "  █", "  █", "  █", "  █"],
            '2' => vec!["███", "  █", "███", "█  ", "███"],
            '3' => vec!["███", "  █", "███", "  █", "███"],
            '4' => vec!["█ █", "█ █", "███", "  █", "  █"],
            '5' => vec!["███", "█  ", "███", "  █", "███"],
            '6' => vec!["███", "█  ", "███", "█ █", "███"],
            '7' => vec!["███", "  █", "  █", "  █", "  █"],
            '8' => vec!["███", "█ █", "███", "█ █", "███"],
            '9' => vec!["███", "█ █", "███", "  █", "███"],
            _ => vec![" ", " ", " ", " ", " "],
        };
        for i in 0..5 {
            lines[i].push_str(digit_lines[i]);
            lines[i].push_str("  ");
        }
    }
    lines.join("\n")
}

fn draw_game_over(f: &mut Frame, area: Rect, app: &App, _won: bool) {
    let text = vec![
        Line::from(app.feedback.clone().bold().fg(if app.feedback.contains("Correct") { MOCHA_GREEN } else { MOCHA_RED })),
        Line::from(""),
        Line::from("Press Enter to return to Main Menu".fg(MOCHA_SUBTEXT0)),
    ];
    let para = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(MOCHA_SURFACE2)).bg(MOCHA_MANTLE));
    
    let area = centered_rect(50, 30, area);
    f.render_widget(para, area);
}

fn draw_highscore_input(f: &mut Frame, area: Rect, app: &App) {
    let score = app.last_score.as_ref().map(|s| s.score).unwrap_or(0);
    let text = vec![
        Line::from("NEW HIGH SCORE!".bold().fg(MOCHA_GREEN)),
        Line::from(format!("Score: {}", score).fg(MOCHA_YELLOW)),
        Line::from(""),
        Line::from("Enter your name:".fg(MOCHA_TEXT)),
    ];
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(centered_rect(50, 40, area));

    f.render_widget(Paragraph::new(text).alignment(Alignment::Center), chunks[0]);
    
    let input = Paragraph::new(app.guess_input.as_str())
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(MOCHA_PINK)).bg(MOCHA_MANTLE))
        .alignment(Alignment::Center);
    f.render_widget(input, chunks[1]);
}

fn draw_nina_easter_egg(f: &mut Frame, area: Rect) {
    let cat = r#"
    /\_____/\
   /  o   o  \
  ( ==  ^  == )
   )         (
  (           )
 ( (  )   (  ) )
(__(__)___(__)__)
"#;
    let para = Paragraph::new(format!("{}\n\nMeow! Press Enter to continue...", cat))
        .alignment(Alignment::Center)
        .fg(MOCHA_PINK)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(MOCHA_SURFACE2)).bg(MOCHA_MANTLE));
    
    let area = centered_rect(50, 40, area);
    f.render_widget(para, area);
}

fn draw_scoreboard(f: &mut Frame, area: Rect, app: &mut App) {
    let header_cells = ["Rank", "Name", "Diff", "Params", "Max", "Score", "Att", "Time"]
        .iter()
        .map(|h| Span::styled(*h, Style::default().fg(MOCHA_TEAL).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = app.scoreboard.entries.iter().enumerate().map(|(i, entry)| {
        let params = format!("{}/{}a/{}s", entry.max_number, entry.max_attempts, entry.max_time_seconds);
        let color = if Some(i) == app.table_state.selected() { MOCHA_SAPPHIRE } else { MOCHA_TEXT };
        Row::new(vec![
            Span::raw((i + 1).to_string()),
            Span::raw(entry.name.clone()),
            Span::raw(entry.difficulty.clone()),
            Span::raw(params),
            Span::raw(entry.max_score.to_string()),
            Span::raw(entry.score.to_string()),
            Span::raw(entry.attempts.to_string()),
            Span::raw(entry.time_seconds.to_string()),
        ]).style(Style::default().fg(color))
    });

    let table = Table::new(rows, [
        Constraint::Length(4),
        Constraint::Length(12),
        Constraint::Length(8),
        Constraint::Length(15),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(4),
        Constraint::Length(6),
    ])
    .header(header)
    .block(Block::default().title(" Scoreboard ").borders(Borders::ALL).border_style(Style::default().fg(MOCHA_MAUVE)).bg(MOCHA_MANTLE))
    .row_highlight_style(Style::default().bg(MOCHA_SURFACE1).add_modifier(Modifier::BOLD))
    .highlight_symbol(">> ");

    f.render_stateful_widget(table, centered_rect(90, 80, area), &mut app.table_state);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
