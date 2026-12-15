# Word Scramble (Rust)

A simple terminal word-puzzle game written in Rust. The game scrambles an English word and challenges you to guess the original word using a hint and a limited number of attempts.

## Features

- **10 random rounds** per game (drawn from a built-in word list)
- **Scrambled words** with a hint and letter count for each round
- **3 attempts** per word, with score based on how quickly you solve it
- **Hint command** to reveal a letter (costs 1 attempt)
- **Skip/quit** controls and an end-of-game summary

## Scoring

| Result | Points |
|---|---:|
| Correct on 1st try | 10 |
| Correct on 2nd try | 7 |
| Correct on 3rd try | 4 |
| Skipped / failed | 0 |

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain, via `rustup`)

This project has no external crate dependencies.

## Build and Run

From the project root:

```bash
# Run in debug mode
cargo run

# Or build a release binary
cargo build --release
./target/x86_64-unknown-linux-musl/release/word_puzzle
```

> **Note:** This repository includes a local `.cargo/config.toml` that configures the build to use `rust-lld` and the `x86_64-unknown-linux-musl` target. This was added to make the project build in a minimal environment without a system C linker. On a typical machine with a working linker, you can delete `.cargo/config.toml` (or adjust it) and build with the default target.

## How to Play

1. Start the game with `cargo run`.
2. For each round, you'll see a scrambled word, a hint, and the word length.
3. Type your guess and press Enter.
4. Use the in-game commands when needed:

| Command | Action |
|---|---|
| `:hint` | Reveal one letter (costs 1 attempt) |
| `:skip` | Skip the current word (no points) |
| `:quit` | End the game and show your summary |

Example round:

```text
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Round 1/10
Scrambled word : IRRVE
Hint           : A flowing body of water
Length         : 5 letters
Attempts       : 3
Commands       : :hint (reveal a letter, costs 1 attempt) | :skip | :quit
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Word: _ _ _ _ _
Your guess (3 attempt(s) left): river

✅ Correct! The word was: RIVER
You earned 10 point(s) this round.
```

## Project Structure

```text
.
├── .cargo/
│   └── config.toml   # Local build/linker configuration
├── Cargo.toml        # Package metadata
├── README.md         # This file
└── src/
    └── main.rs       # Game implementation
```

## Customizing the Word List

The word list is defined in `src/main.rs` as the `WORDS` constant (a list of word/hint pairs). To add or change words, edit that array and rebuild:

```rust
WordEntry { word: "planet", hint: "A celestial body orbiting a star" },
```

## License

This project is provided as a simple example. Use and modify it freely.
