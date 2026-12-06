# Block Game (Rust)

An original falling-block puzzle game, written in Rust as part of a language
comparison project. The full game rules are in [design.txt](design.txt).

## Requirements

- Rust (stable, 1.88 or newer) via [rustup](https://rustup.rs):

  ```sh
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- On Linux, the ALSA development headers (for sound) and a desktop with
  X11 or Wayland and OpenGL. On Debian/Ubuntu/Mint:

  ```sh
  sudo apt install build-essential pkg-config libasound2-dev
  ```

The Rust libraries (macroquad, cpal, cucumber) are downloaded by Cargo on the
first build.

## Build

```sh
cargo build --release
```

The executable is `target/release/block_game`.

## Run

```sh
cargo run --release
```

### Controls

| Key            | Action                               |
|----------------|--------------------------------------|
| Left / Right   | Move (hold to repeat)                |
| Down           | Soft drop (hold)                     |
| Space          | Hard drop                            |
| Z              | Rotate counter-clockwise             |
| X or Up        | Rotate clockwise                     |
| Esc or P       | Pause / resume                       |
| Q (paused)     | Quit to the main menu                |
| Up / Down      | Choose a menu item                   |
| Left / Right   | Change an option value               |
| Enter          | Select                               |
| Esc            | Back                                 |

### High scores

High scores are saved to `scores.txt` next to the executable, so with
`cargo run --release` that is `target/release/scores.txt` (and
`target/debug/scores.txt` for debug builds). Delete the file to reset the
list. It is ignored by git.

If no sound device is available the game still runs, silently, and prints
`audio disabled: ...` to the terminal.

## Test

```sh
cargo test
```

This runs:

- the Gherkin scenarios in `tests/features/*.feature` (the main tests), via
  the step definitions in `tests/features.rs`, and
- a couple of small unit tests for the music data.

The tests don't open a window or play sound; they drive the game logic
directly with simulated key presses and time ("When 800 ms pass").

To run only some scenarios, filter by scenario name (a case-sensitive regex):

```sh
cargo test --test features -- --name "Hard drop"
```

or run a single feature file:

```sh
cargo test --test features -- --input tests/features/rotation.feature
```

## Project layout

```
design.txt            game rules and technical design
src/main.rs           window, keyboard, drawing (macroquad), audio device
src/lib.rs            the game logic library:
  app.rs              screens, menus, options, auto-repeat, high score entry
  game.rs             one game: falling piece, gravity, locking, scoring
  board.rs piece.rs   the play area and the seven pieces
  bag.rs rng.rs       the "bag of 7" piece order
  rules.rs            speed and scoring tables
  scores.rs           high score list and scores.txt
  input.rs sound.rs   keys and sounds as the library sees them
  audio/              synthesizer, music, sound effects, cpal output
tests/features/       Gherkin .feature files
tests/features.rs     cucumber step definitions
```
