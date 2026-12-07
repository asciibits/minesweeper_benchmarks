use std::{
    env, fs,
    path::Path,
    time::Instant,
};

use minesweeper_solver::{
    Board, BoardConfig, BoardHunter, DifficultyLevel, Game, HuntCriteria, Point,
};

struct CorpusEntry {
    board: Board,
    start: Point,
}

fn generate_corpus(out_path: &Path, count: usize) {
    let criteria = HuntCriteria::no_guess()
        .with_waves(DifficultyLevel::EndgameMineCount, ..=0)
        .with_waves(DifficultyLevel::MineCount, ..=0)
        .with_waves(DifficultyLevel::Complex, ..=0);
    let mut hunter = BoardHunter::new(BoardConfig::EXPERT, criteria);
    let start = Point::new(15, 7);

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).unwrap();
    }

    let mut out = String::new();
    for i in 0..count {
        let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul((i as u64) + 1);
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

fn run_bench(corpus_path: &Path) {
    let entries = load_corpus(corpus_path);
    assert!(!entries.is_empty(), "corpus is empty");

    // Warmup
    let warmup = entries.len().min(200);
    for entry in &entries[..warmup] {
        let mut game = Game::from_board(entry.board.clone());
        game.expand_points([entry.start]);
        while !game.mine_field().is_won() {
            assert!(game.mine_field_mut().solve_until_safe());
            assert!(game.expand_inferred_safe());
        }
    }

    // Timed batch (pure in-memory solve + reveal loop)
    let t0 = Instant::now();
    for entry in &entries {
        let mut game = Game::from_board(entry.board.clone());
        game.expand_points([entry.start]);
        while !game.mine_field().is_won() {
            assert!(game.mine_field_mut().solve_until_safe());
            assert!(game.expand_inferred_safe());
        }
    }
    let elapsed = t0.elapsed();
    let us_per_board = elapsed.as_secs_f64() * 1e6 / entries.len() as f64;
    println!(
        "[rust] {} boards in {:.2?} ({:.2} us/board)",
        entries.len(),
        elapsed,
        us_per_board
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
            generate_corpus(out, count);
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
