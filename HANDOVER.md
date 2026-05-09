# Project Handover: Rust Number Guessing Game

## Overview
This is a terminal-based "Guess the Number" game implemented in Rust. It has evolved from a simple random number generator into a feature-complete application with scoring, persistence, and visual flair.

## Technical Architecture
- **Language**: Rust (Edition 2024)
- **Dependencies**: 
  - `rand` (0.10.1): Used for secret number generation dynamically based on difficulty (`rand::random_range(1..=max_num)`).
  - `serde` & `serde_json`: Used for serializing/deserializing the scoreboard to `scoreboard.json` and configuration to `config.json`.
  - `colored`, `console`, `dialoguer`: Used to power the Terminal UI, providing screen management, ANSI coloring, and interactive prompts.
- **Key Modules in `main.rs`**:
  - `GameConfig`, `DifficultyLevel`, & `ThemeConfig`: Manages the parameters for Easy, Medium, and Hard difficulties, along with UI colors.
  - `ScoreEntry`: Struct representing a single player's result.
  - `Scoreboard`: Handles file I/O, sorting (high-to-low), and specialized leaderboard display.

## Key Features & Logic
1. **Configurable Difficulty & Theming**: Generates `config.json` with customizable ranges, attempts, and time limits for Easy, Medium, and Hard. It also contains a `theme` section for mapping UI states (e.g., success, error, banner) to specific terminal colors.
2. **Game Loop**: Nested structure—Outer loop for replaying games, inner loop for difficulty selection and the attempt limit.
3. **Scoring System**: 
   - `Score = ((Max Attempts + 1 - Used Attempts) * 500) + (Remaining Time * 2)`.
   - Max time: 30s. Exceeding this results in a score of 0.
3. **Scoreboard Display**:
   - Displays Top 10 globally.
   - If player is outside Top 10, displays `±5` ranks around the player's current position.
   - Uses field-based comparison for highlighting the current entry.
4. **UX/UI**:
   - ASCII Art banner (85 chars wide).
   - Rules box perfectly aligned to the banner width.
   - 3-2-1 countdown using `std::thread::sleep` after the player presses Enter.
   - Input sanitization for non-numeric entries.

## Current State
- **Build Status**: Passing `cargo check`.
- **Files**:
  - `src/main.rs`: Full source code.
  - `Cargo.toml`: Dependency management.
  - `README.md`: End-user documentation.
  - `scoreboard.json`: Local persistence (created on first save).

## Potential Next Steps
- Add unit tests for the scoring formula.
- Implement difficulty levels (different ranges or attempt limits).
- Add color support using a crate like `colored` or `termion`.
