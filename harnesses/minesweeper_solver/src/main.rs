use std::{env, fs, path::Path, time::Instant};

use minesweeper_solver::{
    Board, BoardConfig, BoardHunter, Game, HuntCriteria, Point,
};

struct CorpusEntry {
    board: Board,
    start: Point,
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn generate_corpus(out_path: &Path, count: usize, mode: &str) {
    let (config, criteria) = match mode {
        "hard_noguess" => (
            BoardConfig::EXPERT,
            HuntCriteria::no_guess().with_difficulty_score(8.0..),
        ),
        "dense" => (
            BoardConfig::new(30, 16, 125),
            HuntCriteria::new().with_guesses(..=2),
        ),
        _ => (BoardConfig::EXPERT, HuntCriteria::easy()),
    };
    let mut hunter = BoardHunter::new(config, criteria);

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).unwrap();
    }

    let mut out = String::new();
    for i in 0..count {
        let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul((i as u64) + 1);
        let r = splitmix64(seed);
        let start = Point::new((r as u32) % config.width(), ((r >> 32) as u32) % config.height());
        let hunted = hunter.hunt(start, seed).unwrap();
        let b = hunted.board();
        out.push_str(&format!(
            "{} {} {} {} {}",
            b.width(),
            b.height(),
            b.mine_count(),
            start.x,
            start.y
        ));
        for m in b.mines() {
            out.push_str(&format!(" {},{}", m.x, m.y));
        }
        out.push('\n');
    }
    fs::write(out_path, out).unwrap();
    println!("Generated {count} boards -> {}", out_path.display());
}

fn generate_random_corpus(
    out_path: &Path,
    count: usize,
    zero_area: bool,
    w: u32,
    h: u32,
    mines: usize,
) {

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).unwrap();
    }

    let mut out = String::new();
    for i in 0..count {
        let mut rng = 0xD1B5_4A32_D192_ED03u64
            .wrapping_mul((i as u64) + 1)
            .wrapping_add(if zero_area { 1 } else { 2 });
        rng = splitmix64(rng);
        let sx = (rng as u32) % w;
        let sy = ((rng >> 32) as u32) % h;

        let mut candidates: Vec<(u32, u32)> = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let dx = x.abs_diff(sx);
                let dy = y.abs_diff(sy);
                if zero_area {
                    if dx <= 1 && dy <= 1 {
                        continue;
                    }
                } else if dx == 0 && dy == 0 {
                    continue;
                }
                candidates.push((x, y));
            }
        }

        // Fisher-Yates shuffle for first `mines` elements
        for j in 0..mines {
            rng = splitmix64(rng);
            let k = j + (rng as usize) % (candidates.len() - j);
            candidates.swap(j, k);
        }

        out.push_str(&format!("{w} {h} {mines} {sx} {sy}"));
        for &(mx, my) in &candidates[..mines] {
            out.push_str(&format!(" {mx},{my}"));
        }
        out.push('\n');
    }
    fs::write(out_path, out).unwrap();
    println!("Generated {count} random boards -> {}", out_path.display());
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
            let board = Board::from_points(minesweeper_solver::Dimensions::new(w, h), mines);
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
        Some("generate") => {
            let out = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../../corpus/expert_easy.txt"));
            let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1_000);
            let mode = args.get(4).map(String::as_str).unwrap_or("easy");
            generate_corpus(out, count, mode);
        }
        Some("generate_random") => {
            let out = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../../corpus/expert_random_zero.txt"));
            let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1_000);
            let zero_area = args.get(4).map(String::as_str) != Some("safe");
            let w: u32 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(30);
            let h: u32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(16);
            let mines: usize = args.get(7).and_then(|s| s.parse().ok()).unwrap_or(99);
            generate_random_corpus(out, count, zero_area, w, h, mines);
        }
        Some("bench") => {
            let corpus = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../../corpus/expert_easy.txt"));
            run_bench(corpus);
        }
        _ => {
            eprintln!("Usage:");
            eprintln!("  cargo run --release -- generate [out_path] [count]");
            eprintln!("  cargo run --release -- bench [corpus_path]");
            std::process::exit(1);
        }
    }
}
