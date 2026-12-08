use std::{env, fs, path::Path, time::Instant};

use minesweeper_solver::{Board, Dimensions, Game, Point};

struct CorpusEntry {
    board: Board,
    start: Point,
}

fn load_corpus(path: &Path) -> Vec<CorpusEntry> {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut parts = line.split_whitespace();
            let w: u32 = parts.next().unwrap().parse().unwrap();
            let h: u32 = parts.next().unwrap().parse().unwrap();
            let _m: u32 = parts.next().unwrap().parse().unwrap();
            let sx: u32 = parts.next().unwrap().parse().unwrap();
            let sy: u32 = parts.next().unwrap().parse().unwrap();
            let mines: Vec<Point> = parts
                .map(|tok| {
                    let (x, y) = tok.split_once(',').unwrap();
                    Point::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect();
            let board = Board::from_points(Dimensions::new(w, h), mines);
            CorpusEntry {
                board,
                start: Point::new(sx, sy),
            }
        })
        .collect()
}

fn solve_one(entry: &CorpusEntry) -> bool {
    let mut game = Game::from_board(entry.board.clone());
    game.expand_points([entry.start]);
    while !game.mine_field().is_won() {
        if game.mine_field_mut().solve_until_safe() {
            if !game.expand_inferred_safe() {
                return false;
            }
        } else {
            game.mine_field_mut().calculate_probabilities();
            let Some(guess) = game.mine_field_mut().best_guess() else {
                return false;
            };
            if entry.board.is_mine(guess) {
                return false;
            }
            game.expand_points([guess]);
        }
    }
    true
}

fn run_bench(corpus_path: &Path) {
    let entries = load_corpus(corpus_path);
    assert!(!entries.is_empty(), "corpus is empty");

    // Warmup
    let warmup = entries.len().min(500);
    for entry in &entries[..warmup] {
        solve_one(entry);
    }

    // Timed batch (pure in-memory solve + reveal loop)
    let mut wins = 0usize;
    let mut won_ns = 0u128;
    let t0 = Instant::now();
    for entry in &entries {
        let bt0 = Instant::now();
        if solve_one(entry) {
            won_ns += bt0.elapsed().as_nanos();
            wins += 1;
        }
    }
    let elapsed = t0.elapsed();
    let us_per_board = elapsed.as_secs_f64() * 1e6 / entries.len() as f64;
    let us_per_won = if wins > 0 {
        (won_ns as f64 / 1000.0) / wins as f64
    } else {
        0.0
    };
    println!(
        "[rust] {} boards ({} won) in {:.2?} ({:.2} us/board, {:.2} us/won)",
        entries.len(),
        wins,
        elapsed,
        us_per_board,
        us_per_won
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("bench") => {
            let corpus = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../../corpus/expert_easy.txt"));
            run_bench(corpus);
        }
        _ => {
            eprintln!("Usage:");
            eprintln!("  minesweeper_bench bench [corpus_path]");
            std::process::exit(1);
        }
    }
}
