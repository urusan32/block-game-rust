# Block Game

An original falling-block puzzle game.
`design.txt` is the spec. When a game rule changes, update `design.txt` and the
feature files along with the code.

## Working with the user

- Don't install packages. Tell the user what to run (e.g. `sudo apt install ...`).
- Tests are high-level Gherkin scenarios. Add or change scenarios for any rule change.
- Commit only when asked.
- Keep it original: no "Tetris" name and no recognizable existing music or artwork.

## Environment

- Rust is installed with rustup; in a fresh shell run `source ~/.cargo/env`
  before `cargo` if it's not on PATH.
- The system libraries are already installed (libasound2-dev, X11, GL).
- The machine has a display (`DISPLAY=:0`), so `cargo run --release` opens a
  real window. There is no `xdotool`, so the agent can't send keys to the
  window. It can take a screenshot with `xwd -id <window id>` (find the id
  with `xwininfo -root -tree | grep "Block Game"`) and convert it to PNG to
  look at it. Only the main menu has been checked this way; the gameplay
  screens and the audio have only been seen and heard by the user.

## Commands

- `cargo test`: all Gherkin scenarios plus a few unit tests. Must pass.
- `cargo clippy --all-targets` and `cargo fmt`: keep both clean.
- `cargo test --test features -- --name "<regex>"` or
  `-- --input tests/features/<file>.feature` to run a subset.

## Code layout and conventions

- All rules live in the library (`src/lib.rs` and modules). It never reads
  the real clock, keyboard or randomness: `App::update(ms, &Input)` is the
  only way in, and it steps time 1 ms at a time. `src/main.rs` (macroquad) only
  reads input, draws from App state and forwards sounds/music to the audio
  output. Keep it that way so the tests stay deterministic.
- Steps in `tests/features.rs` drive the App through key presses and time,
  not by calling game methods. Exceptions are setup steps (setting the board,
  score, line count) that would be slow to reach by playing.
- Board ASCII in steps: `#` locked, `@` falling piece, `.` empty. "the board:"
  and "the bottom rows are:" use the bottom rows; "the top rows are:" the top.
- Tests use a ScriptedSource. The default piece order is "T I O S Z J L",
  repeating; set it with `Given the pieces come in the order "..."` before
  `Given a new game`.
- Each scenario gets its own temp directory for scores.txt.
- Board rows are numbered from the top (row 0). The I piece's bounding box
  starts at row -1; this is what blocks it from standing up at spawn.
- Music is written as note strings in `src/audio/music.rs` ("NOTE/STEPS",
  STEPS in sixteenth notes). All tracks of a theme must have the same total
  length; a unit test checks this.
- Choices made where the spec was open are listed in design.txt under
  "Decisions where the spec is open". Add new ones there.
