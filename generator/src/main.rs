use std::{env, fs, path::Path};

use minesweeper_solver::{BoardConfig, BoardHunter, HuntCriteria, HuntStart};

fn write_hunted_corpus(
    out_path: &Path,
    count: usize,
    config: BoardConfig,
    criteria: HuntCriteria,
) {
    let mut hunter = BoardHunter::new(config, criteria);

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).unwrap();
    }

    let mut out = String::new();
    for i in 0..count {
        let hunted = hunter.hunt(i as u64).unwrap();
        let b = hunted.board();
        let actual_start = hunted.start().unwrap();
        out.push_str(&format!(
            "{} {} {} {} {}",
            b.width(),
            b.height(),
            b.mine_count(),
            actual_start.x,
            actual_start.y
        ));
        for m in b.mines() {
            out.push_str(&format!(" {},{}", m.x, m.y));
        }
        out.push('\n');
    }
    fs::write(out_path, out).unwrap();
    println!("Generated {count} boards -> {}", out_path.display());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("generate") => {
            let out = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../corpus/expert_easy.txt"));
            let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1_000);
            let mode = args.get(4).map(String::as_str).unwrap_or("easy");
            let (config, criteria) = match mode {
                "hard_noguess" => (
                    BoardConfig::EXPERT,
                    HuntCriteria::no_guess().with_difficulty_score(8.0..),
                ),
                "dense" => (
                    BoardConfig::new(30, 16, 125),
                    HuntCriteria::no_guess().with_guesses(..=2),
                ),
                _ => (BoardConfig::EXPERT, HuntCriteria::easy()),
            };
            write_hunted_corpus(out, count, config, criteria);
        }
        Some("generate_random") => {
            let out = args
                .get(2)
                .map(Path::new)
                .unwrap_or_else(|| Path::new("../corpus/expert_random_zero.txt"));
            let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1_000);
            let zero_area = args.get(4).map(String::as_str) != Some("safe");
            let w: u32 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(30);
            let h: u32 = args.get(6).and_then(|s| s.parse().ok()).unwrap_or(16);
            let mines: u32 = args.get(7).and_then(|s| s.parse().ok()).unwrap_or(99);
            let start = if zero_area {
                HuntStart::RandomZeroRegion
            } else {
                HuntStart::RandomSafeCell
            };

            write_hunted_corpus(
                out,
                count,
                BoardConfig::new(w, h, mines),
                HuntCriteria::new().with_start(start),
            );
        }
        _ => {
            eprintln!("Usage:");
            eprintln!(
                "  cargo run --release -- generate [out_path] [count] [easy|hard_noguess|dense]"
            );
            eprintln!("  cargo run --release -- generate_random [out_path] [count] [zero|safe] [w] [h] [mines]");
            std::process::exit(1);
        }
    }
}
