use std::{env, fs, path::Path, time::Instant};

use minesweeper_rs::game::{CellState, Game, GameState};

struct CorpusEntry {
    board_text: String,
    start_x: usize,
    start_y: usize,
}

fn load_corpus(path: &Path) -> Vec<CorpusEntry> {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut parts = line.split_whitespace();
            let w: usize = parts.next().unwrap().parse().unwrap();
            let h: usize = parts.next().unwrap().parse().unwrap();
            let _m: usize = parts.next().unwrap().parse().unwrap();
            let sx: usize = parts.next().unwrap().parse().unwrap();
            let sy: usize = parts.next().unwrap().parse().unwrap();

            let mut grid = vec![vec![0i8; w]; h];
            for tok in parts {
                let (xs, ys) = tok.split_once(',').unwrap();
                let mx: usize = xs.parse().unwrap();
                let my: usize = ys.parse().unwrap();
                grid[my][mx] = -1;
            }
            for y in 0..h {
                for x in 0..w {
                    if grid[y][x] == -1 {
                        continue;
                    }
                    let mut count = 0i8;
                    for dy in -1isize..=1 {
                        for dx in -1isize..=1 {
                            if dx == 0 && dy == 0 {
                                continue;
                            }
                            let nx = x as isize + dx;
                            let ny = y as isize + dy;
                            if nx >= 0
                                && nx < w as isize
                                && ny >= 0
                                && ny < h as isize
                                && grid[ny as usize][nx as usize] == -1
                            {
                                count += 1;
                            }
                        }
                    }
                    grid[y][x] = count;
                }
            }

            let mut board_text = String::with_capacity(w * h * 2 + h);
            for y in 0..h {
                for x in 0..w {
                    if x > 0 {
                        board_text.push(' ');
                    }
                    if grid[y][x] == -1 {
                        board_text.push('*');
                    } else if grid[y][x] == 0 {
                        board_text.push('.');
                    } else {
                        board_text.push((b'0' + grid[y][x] as u8) as char);
                    }
                }
                board_text.push('\n');
            }

            CorpusEntry {
                board_text,
                start_x: sx,
                start_y: sy,
            }
        })
        .collect()
}

fn solve_board(entry: &CorpusEntry) -> bool {
    let mut game = Game::from_text(&entry.board_text).unwrap();
    game.reveal(entry.start_x, entry.start_y);

    while game.state == GameState::Playing {
        let probs = game.calculate_all_bomb_probs();
        let mut progressed = false;
        let mut min_prob = f64::INFINITY;
        let mut best_idx = None;

        for (idx, &p) in probs.iter().enumerate() {
            let x = idx % game.width;
            let y = idx / game.width;
            if game.get_cell(x, y).state != CellState::Covered {
                continue;
            }
            if p < 1e-4 {
                game.reveal(x, y);
                progressed = true;
                if game.state != GameState::Playing {
                    break;
                }
            } else if p > 1.0 - 1e-4 {
                game.flag(x, y);
                progressed = true;
            } else if p < min_prob {
                min_prob = p;
                best_idx = Some((x, y));
            }
        }

        if !progressed {
            if let Some((x, y)) = best_idx {
                game.reveal(x, y);
            } else {
                break;
            }
        }
    }

    game.state == GameState::Won
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let corpus_path = args
        .get(1)
        .map(Path::new)
        .unwrap_or_else(|| Path::new("../../corpus/expert_easy.txt"));
    let entries = load_corpus(corpus_path);
    assert!(!entries.is_empty(), "corpus is empty");

    let warmup = entries.len().min(50);
    for entry in &entries[..warmup] {
        solve_board(entry);
    }

    let mut wins = 0usize;
    let mut won_ns = 0u128;
    let t0 = Instant::now();
    for entry in &entries {
        let bt0 = Instant::now();
        if solve_board(entry) {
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
        "[minesweeper-rs] {} boards ({} won) in {:.2?} ({:.2} us/board, {:.2} us/won)",
        entries.len(),
        wins,
        elapsed,
        us_per_board,
        us_per_won
    );
}
