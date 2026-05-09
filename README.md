# Rust Number Guessing Game

A feature-rich, terminal-based number guessing game written in Rust.

## Features
- **Classic Gameplay**: Guess the randomly generated number within a dynamic range based on your selected difficulty.
- **Difficulty Levels**: Choose from Easy (1-10, 3 attempts), Medium (1-50, 6 attempts), or Hard (1-100, 10 attempts). These settings can be easily customized via a `config.json` file generated on the first run.
- **Dynamic Scoring**: Earn a score based on how quickly you guess the number and how many attempts you have left. The score scales with the difficulty level. If you take longer than 30 seconds, your score is 0.
- **Persistent Scoreboard**: Saves your high scores locally (`scoreboard.json`). Displays the top 10 players globally and shows your immediate rank neighborhood if you fall outside the top tier.
- **Aesthetics & UI**: Features a stylized ASCII art welcome banner, an interactive 3-2-1 countdown, terminal screen clearing for a clean layout, and visual "health bars" to track your remaining attempts. Navigation is powered by interactive menus (`dialoguer`) rather than raw text input. All UI colors (banner, errors, successes) are fully customizable via the `config.json` file.

## Prerequisites
To run this game, you need to have [Rust and Cargo](https://rustup.rs/) installed on your machine.

## How to Run

1. Open your terminal.
2. Navigate to the project directory.
3. Build and run the project using Cargo:

```bash
cargo run
```

*(Note: The first time you run this command, Cargo will download and compile the necessary dependencies like `rand` and `serde`.)*

## How to Play
1. Launch the game using the command above.
2. Read the rules and press **Enter** to begin the round and start the countdown.
3. When prompted, type your guess (a number between 1 and 100) and press Enter.
4. The game will give you feedback: **Too small!** or **Too big!**.
5. Keep guessing until you find the number or run out of attempts.
6. If you win, you'll receive a score based on your speed and accuracy. You can choose to save your name to the global leaderboard.
