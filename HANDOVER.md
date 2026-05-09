# Project Handover: Rust Number Guessing Game

## Overview
This is a terminal-based "Guess the Number" game implemented in Rust. It has evolved from a simple random number generator into a feature-complete application with scoring, persistence, and visual flair.

## Technical Architecture
- **Language**: Rust (Edition 2024)
- **Framework**: `ratatui` (0.30.0) with `crossterm` backend.
- **Theming**: Implements a hardcoded **Catppuccin Mocha** color palette for all UI components.
- **Dependencies**: 
  - `rand` (0.8.6): Used for secret number generation.
  - `serde` & `serde_json`: Used for persistence of scoreboard and config.
  - `ratatui` & `crossterm`: Power the reactive event loop and UI rendering.
- **Key Modules in `main.rs`**:
  - `App`: Central state manager holding `Screen` state, game parameters, and UI states (`ListState`, `TableState`).
  - `Screen`: Enum representing the current UI view (MainMenu, DifficultySelect, Playing, etc.).
  - `Scoreboard`: Manages `scoreboard.json`.

## Key Features & Logic
1. **Reactive TUI**: Transitioned from blocking IO to an event-driven loop with 50ms polling.
2. **Dynamic UI Rendering**: Modular drawing functions (`draw_main_menu`, `draw_playing`, etc.) using Ratatui's layout and widget systems. Includes a visual **Number Line Range Indicator** that narrows as the player guesses.
3. **Accessibility Hints**: "Too small! ↑" and "Too big! ↓" hints are color-coded and include directional icons to help younger players.
4. **Keyboard-Only Navigation**: 
   - 'P' to Play, 'S' for Scoreboard, 'Q' to Quit.
   - Arrow keys for lists and tables.
   - Numeric input for guesses; textual input for high-score names.
5. **Scoring System**: 
   - `Score = ((Max Attempts + 1 - Used Attempts) * 500) + (Remaining Time * 2)`.
   - Time limit defined per difficulty in `config.json`.

## Current State
- **Build Status**: Passing `cargo check`.
- **UI**: Centered, responsive, and themed.
- **Files**:
  - `src/main.rs`: Full TUI implementation.
  - `Cargo.toml`: Dependency updates (removed `dialoguer`, `colored`, `console`).
  - `README.md` & `HANDOVER.md`: Updated documentation.

## Potential Next Steps
- Add unit tests for the scoring formula.
- Add sound effects using a crate like `rodio`.
- Implement a global high-score server/API.
