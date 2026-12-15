use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

/// Simple linear congruential generator for randomness without external crates.
struct Rng {
    state: u64,
}

impl Rng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        // Mix a bit so quick successive calls differ.
        let seed = nanos ^ (nanos >> 33) ^ 0xA5A5_5A5A_1234_5678;
        Self { state: if seed == 0 { 1 } else { seed } }
    }

    fn next_u32(&mut self) -> u32 {
        // LCG constants from Numerical Recipes
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 32) as u32
    }

    fn gen_range(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        (self.next_u32() as usize) % upper
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        if items.len() <= 1 {
            return;
        }
        for i in (1..items.len()).rev() {
            let j = self.gen_range(i + 1);
            items.swap(i, j);
        }
    }
}

#[derive(Clone, Copy)]
struct WordEntry {
    word: &'static str,
    hint: &'static str,
}

const WORDS: &[WordEntry] = &[
    WordEntry { word: "apple", hint: "A common fruit that keeps the doctor away" },
    WordEntry { word: "bridge", hint: "A structure built to cross water or a valley" },
    WordEntry { word: "castle", hint: "A large fortified building from medieval times" },
    WordEntry { word: "dragon", hint: "A mythical fire-breathing creature" },
    WordEntry { word: "forest", hint: "A large area covered with trees" },
    WordEntry { word: "garden", hint: "A place where flowers and vegetables grow" },
    WordEntry { word: "harbor", hint: "A sheltered place where ships dock" },
    WordEntry { word: "island", hint: "Land surrounded by water" },
    WordEntry { word: "jungle", hint: "A dense tropical forest" },
    WordEntry { word: "kitten", hint: "A young cat" },
    WordEntry { word: "lantern", hint: "A portable light source" },
    WordEntry { word: "mountain", hint: "A very tall natural elevation of earth" },
    WordEntry { word: "notebook", hint: "Something you write notes in" },
    WordEntry { word: "ocean", hint: "A vast body of salt water" },
    WordEntry { word: "planet", hint: "A celestial body orbiting a star" },
    WordEntry { word: "puzzle", hint: "A game or problem that tests ingenuity" },
    WordEntry { word: "river", hint: "A flowing body of water" },
    WordEntry { word: "silver", hint: "A shiny precious metal" },
    WordEntry { word: "thunder", hint: "The loud sound that follows lightning" },
    WordEntry { word: "umbrella", hint: "Used to stay dry in the rain" },
    WordEntry { word: "voyage", hint: "A long journey, often by sea" },
    WordEntry { word: "whisper", hint: "To speak very softly" },
    WordEntry { word: "yellow", hint: "The color of the sun" },
    WordEntry { word: "zephyr", hint: "A gentle, mild breeze" },
    WordEntry { word: "anchor", hint: "Keeps a ship from drifting" },
    WordEntry { word: "breeze", hint: "A light wind" },
    WordEntry { word: "candle", hint: "Wax with a wick that gives light" },
    WordEntry { word: "desert", hint: "A dry, sandy region with little rain" },
    WordEntry { word: "echo", hint: "A sound that reflects back" },
    WordEntry { word: "fossil", hint: "Preserved remains of ancient life" },
];

fn scramble_word(rng: &mut Rng, word: &str) -> String {
    let mut chars: Vec<char> = word.chars().collect();
    if chars.len() <= 1 {
        return word.to_string();
    }

    // Try a few times to avoid returning the original word.
    for _ in 0..10 {
        rng.shuffle(&mut chars);
        let scrambled: String = chars.iter().collect();
        if scrambled != word {
            return scrambled;
        }
    }

    // Fallback: rotate once if shuffle kept it the same.
    chars.rotate_left(1);
    chars.into_iter().collect()
}

fn prompt(message: &str) -> io::Result<Option<String>> {
    print!("{}", message);
    io::stdout().flush()?;
    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input)?;
    if bytes == 0 {
        // EOF
        return Ok(None);
    }
    Ok(Some(input.trim().to_string()))
}

fn mask_word(word: &str, revealed: &[bool]) -> String {
    word.chars()
        .zip(revealed.iter())
        .map(|(ch, &is_revealed)| if is_revealed { ch } else { '_' })
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn reveal_random_letter(rng: &mut Rng, word: &str, revealed: &mut [bool]) -> bool {
    let unrevealed: Vec<usize> = revealed
        .iter()
        .enumerate()
        .filter_map(|(i, &r)| if !r { Some(i) } else { None })
        .collect();
    if unrevealed.is_empty() {
        return false;
    }
    let pick = unrevealed[rng.gen_range(unrevealed.len())];
    revealed[pick] = true;
    // Also reveal any other positions with the same letter.
    let picked_char = word.chars().nth(pick).unwrap();
    for (i, ch) in word.chars().enumerate() {
        if ch == picked_char {
            revealed[i] = true;
        }
    }
    true
}

fn play_round(rng: &mut Rng, entry: WordEntry, round: usize, total_rounds: usize) -> i32 {
    let word = entry.word.to_lowercase();
    let scrambled = scramble_word(rng, &word);
    let max_attempts = 3;
    let mut attempts_left = max_attempts;
    let mut revealed = vec![false; word.chars().count()];

    println!();
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Round {}/{}", round, total_rounds);
    println!("Scrambled word : {}", scrambled.to_uppercase());
    println!("Hint           : {}", entry.hint);
    println!("Length         : {} letters", word.chars().count());
    println!("Attempts       : {}", max_attempts);
    println!("Commands       : :hint (reveal a letter, costs 1 attempt) | :skip | :quit");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    while attempts_left > 0 {
        println!();
        println!("Word: {}", mask_word(&word, &revealed));
        let input = match prompt(&format!("Your guess ({} attempt(s) left): ", attempts_left)) {
            Ok(Some(s)) => s,
            Ok(None) => {
                println!();
                println!("Input closed. Thanks for playing!");
                std::process::exit(0);
            }
            Err(_) => {
                println!("Error reading input. Skipping round.");
                return 0;
            }
        };

        if input.is_empty() {
            println!("Please type a guess, or use :hint / :skip / :quit.");
            continue;
        }

        let guess = input.to_lowercase();

        match guess.as_str() {
            ":quit" | ":q" | "quit" | "exit" => {
                return -1; // signal quit
            }
            ":skip" => {
                println!("Skipped! The word was: {}", word.to_uppercase());
                return 0;
            }
            ":hint" => {
                if revealed.iter().all(|&r| r) {
                    println!("All letters are already revealed!");
                    continue;
                }
                reveal_random_letter(rng, &word, &mut revealed);
                attempts_left -= 1;
                println!("Hint used. A letter was revealed (-1 attempt).");
                if revealed.iter().all(|&r| r) {
                    println!("The whole word is revealed: {}", word.to_uppercase());
                    println!("No points awarded when the full word is revealed by hints.");
                    return 0;
                }
                continue;
            }
            _ => {}
        }

        // Validate guess contains only letters
        if !guess.chars().all(|c| c.is_ascii_alphabetic()) {
            println!("Please enter letters only (A-Z).");
            continue;
        }

        if guess.len() != word.chars().count() {
            println!(
                "Your guess has {} letter(s), but the word has {}. Try again.",
                guess.chars().count(),
                word.chars().count()
            );
            continue;
        }

        if guess == word {
            // Score based on attempts left
            let score_for_round = match attempts_left {
                3 => 10,
                2 => 7,
                1 => 4,
                _ => 1,
            };
            println!();
            println!("✅ Correct! The word was: {}", word.to_uppercase());
            println!("You earned {} point(s) this round.", score_for_round);
            return score_for_round;
        } else {
            attempts_left -= 1;
            if attempts_left > 0 {
                // Give a small feedback: how many letters are in the right position
                let correct_positions = guess
                    .chars()
                    .zip(word.chars())
                    .filter(|(a, b)| a == b)
                    .count();
                println!(
                    "❌ Not quite. {} letter(s) are in the correct position. Try again!",
                    correct_positions
                );
            } else {
                println!();
                println!("❌ Out of attempts! The word was: {}", word.to_uppercase());
            }
        }
    }

    0
}

// (EOF is handled directly in prompt() returning None)

fn pick_rounds(rng: &mut Rng, count: usize) -> Vec<WordEntry> {
    let mut indices: Vec<usize> = (0..WORDS.len()).collect();
    rng.shuffle(&mut indices);
    let take = count.min(indices.len());
    indices.truncate(take);
    indices.into_iter().map(|i| WORDS[i]).collect()
}

fn main() {
    let mut rng = Rng::new();

    println!("╔══════════════════════════════════════════════════╗");
    println!("║           WORD SCRAMBLE PUZZLE GAME              ║");
    println!("╚══════════════════════════════════════════════════╝");
    println!();
    println!("Unscramble the letters to guess the English word.");
    println!("You have 3 attempts per word. Faster guesses earn more points.");
    println!();
    println!("Scoring:");
    println!("  - Correct on 1st try: 10 points");
    println!("  - Correct on 2nd try:  7 points");
    println!("  - Correct on 3rd try:  4 points");
    println!("  - Skip / fail:         0 points");
    println!();

    let rounds = 10usize;
    let selected = pick_rounds(&mut rng, rounds);
    let mut total_score: i32 = 0;
    let mut solved: usize = 0;
    let mut played: usize = 0;

    for (i, entry) in selected.iter().enumerate() {
        let result = play_round(&mut rng, *entry, i + 1, selected.len());
        if result < 0 {
            println!();
            println!("Quitting early...");
            break;
        }
        played += 1;
        if result > 0 {
            solved += 1;
            total_score += result;
        }

        if i + 1 < selected.len() {
            // Brief pause prompt between rounds (unless quitting)
            let cont = match prompt("Press Enter for next round (or type :quit to stop): ") {
                Ok(Some(s)) => s.to_lowercase(),
                Ok(None) => {
                    println!();
                    println!("Input closed. Thanks for playing!");
                    break;
                }
                Err(_) => String::new(),
            };
            if cont == ":quit" || cont == ":q" || cont == "quit" || cont == "exit" {
                println!();
                println!("Quitting early...");
                break;
            }
        }
    }

    println!();
    println!("╔══════════════════════════════════════════════════╗");
    println!("║                  GAME OVER                       ║");
    println!("╚══════════════════════════════════════════════════╝");
    println!("Rounds played : {}", played);
    println!("Words solved  : {}/{}", solved, played);
    println!("Total score   : {} point(s)", total_score);

    let max_possible = (played as i32) * 10;
    if played > 0 {
        let percent = (total_score as f64 / max_possible as f64) * 100.0;
        println!("Accuracy      : {:.0}% of max score", percent);
        let message = if percent >= 90.0 {
            "Amazing! You're a word master! 🌟"
        } else if percent >= 70.0 {
            "Great job! You have a strong vocabulary."
        } else if percent >= 40.0 {
            "Nice effort! Keep practicing."
        } else {
            "Good try! Play again to improve your score."
        };
        println!("{}", message);
    }

    println!();
    println!("Thanks for playing Word Scramble!");
}
