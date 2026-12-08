use std::{env, fs, path::Path, time::Instant};

use minesweeprs::{solve, MineCount, Rule};

const UNKNOWN: u8 = 10;
const KNOWN_MINE: u8 = 9;
const OTHER_TAG: usize = usize::MAX;

struct CorpusEntry {
    w: usize,
    h: usize,
    n_mines: usize,
    start_tile: usize,
    mines: Vec<bool>,
    counts: Vec<u8>,
}

fn load_corpus(path: &Path) -> Vec<CorpusEntry> {
    let text = fs::read_to_string(path).unwrap();
    let mut entries = Vec::new();
    const DX: [isize; 8] = [-1, 0, 1, -1, 1, -1, 0, 1];
    const DY: [isize; 8] = [-1, -1, -1, 0, 0, 1, 1, 1];

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let w: usize = parts.next().unwrap().parse().unwrap();
        let h: usize = parts.next().unwrap().parse().unwrap();
        let n_mines: usize = parts.next().unwrap().parse().unwrap();
        let sx: usize = parts.next().unwrap().parse().unwrap();
        let sy: usize = parts.next().unwrap().parse().unwrap();

        let ntiles = w * h;
        let mut mines = vec![false; ntiles];
        let mut counts = vec![0u8; ntiles];

        for tok in parts {
            let (x, y) = tok.split_once(',').unwrap();
            let mx: usize = x.parse().unwrap();
            let my: usize = y.parse().unwrap();
            mines[my * w + mx] = true;
            for d in 0..8 {
                let nx = mx as isize + DX[d];
                let ny = my as isize + DY[d];
                if nx >= 0 && (nx as usize) < w && ny >= 0 && (ny as usize) < h {
                    counts[ny as usize * w + nx as usize] += 1;
                }
            }
        }

        entries.push(CorpusEntry {
            w,
            h,
            n_mines,
            start_tile: sy * w + sx,
            mines,
            counts,
        });
    }
    entries
}

fn reveal(
    entry: &CorpusEntry,
    state: &mut [u8],
    tile: usize,
    revealed_count: &mut usize,
    unknown_count: &mut usize,
    stack: &mut Vec<usize>,
) -> bool {
    if state[tile] != UNKNOWN {
        return true;
    }
    if entry.mines[tile] {
        return false;
    }
    stack.clear();
    stack.push(tile);
    state[tile] = entry.counts[tile];
    *revealed_count += 1;
    *unknown_count -= 1;

    const DX: [isize; 8] = [-1, 0, 1, -1, 1, -1, 0, 1];
    const DY: [isize; 8] = [-1, -1, -1, 0, 0, 1, 1, 1];

    while let Some(t) = stack.pop() {
        if state[t] != 0 {
            continue;
        }
        let x = (t % entry.w) as isize;
        let y = (t / entry.w) as isize;
        for d in 0..8 {
            let nx = x + DX[d];
            let ny = y + DY[d];
            if nx >= 0 && (nx as usize) < entry.w && ny >= 0 && (ny as usize) < entry.h {
                let nt = ny as usize * entry.w + nx as usize;
                if state[nt] == UNKNOWN {
                    state[nt] = entry.counts[nt];
                    *revealed_count += 1;
                    *unknown_count -= 1;
                    if state[nt] == 0 {
                        stack.push(nt);
                    }
                }
            }
        }
    }
    true
}

fn solve_board(entry: &CorpusEntry) -> bool {
    let ntiles = entry.w * entry.h;
    let target_revealed = ntiles - entry.n_mines;
    let mut state = vec![UNKNOWN; ntiles];
    let mut revealed_count = 0usize;
    let mut unknown_count = ntiles;
    let mut remaining_mines = entry.n_mines;
    let mut stack = Vec::with_capacity(64);
    let mut rules = Vec::with_capacity(128);
    let mut frontier_mask = vec![false; ntiles];

    if !reveal(
        entry,
        &mut state,
        entry.start_tile,
        &mut revealed_count,
        &mut unknown_count,
        &mut stack,
    ) {
        return false;
    }

    const DX: [isize; 8] = [-1, 0, 1, -1, 1, -1, 0, 1];
    const DY: [isize; 8] = [-1, -1, -1, 0, 0, 1, 1, 1];

    while revealed_count < target_revealed {
        rules.clear();
        frontier_mask.fill(false);

        for t in 0..ntiles {
            let v = state[t];
            if v == 0 || v >= KNOWN_MINE {
                continue;
            }
            let x = (t % entry.w) as isize;
            let y = (t / entry.w) as isize;
            let mut flagged = 0usize;
            let mut unk = [0usize; 8];
            let mut unk_len = 0usize;
            for d in 0..8 {
                let nx = x + DX[d];
                let ny = y + DY[d];
                if nx >= 0 && (nx as usize) < entry.w && ny >= 0 && (ny as usize) < entry.h {
                    let nt = ny as usize * entry.w + nx as usize;
                    match state[nt] {
                        KNOWN_MINE => flagged += 1,
                        UNKNOWN => {
                            unk[unk_len] = nt;
                            unk_len += 1;
                            frontier_mask[nt] = true;
                        }
                        _ => {}
                    }
                }
            }
            if unk_len > 0 {
                rules.push(Rule::new(
                    (v as usize).saturating_sub(flagged),
                    unk[..unk_len].iter().copied(),
                ));
            }
        }

        let board_info = MineCount {
            total_cells: unknown_count,
            total_mines: remaining_mines,
        };

        let probs = match solve(&rules, board_info, &OTHER_TAG) {
            Ok(p) => p,
            Err(_) => return false,
        };

        let mut progress = false;
        for (cell, prob) in probs {
            if cell == OTHER_TAG {
                if prob <= 1e-12 {
                    for t in 0..ntiles {
                        if state[t] == UNKNOWN && !frontier_mask[t] {
                            if !reveal(
                                entry,
                                &mut state,
                                t,
                                &mut revealed_count,
                                &mut unknown_count,
                                &mut stack,
                            ) {
                                return false;
                            }
                            progress = true;
                        }
                    }
                } else if prob >= 1.0 - 1e-12 {
                    for t in 0..ntiles {
                        if state[t] == UNKNOWN && !frontier_mask[t] {
                            state[t] = KNOWN_MINE;
                            remaining_mines -= 1;
                            unknown_count -= 1;
                            progress = true;
                        }
                    }
                }
            } else if prob <= 1e-12 {
                if state[cell] == UNKNOWN {
                    if !reveal(
                        entry,
                        &mut state,
                        cell,
                        &mut revealed_count,
                        &mut unknown_count,
                        &mut stack,
                    ) {
                        return false;
                    }
                    progress = true;
                }
            } else if prob >= 1.0 - 1e-12 {
                if state[cell] == UNKNOWN {
                    state[cell] = KNOWN_MINE;
                    remaining_mines -= 1;
                    unknown_count -= 1;
                    progress = true;
                }
            }
        }

        if !progress {
            return false;
        }
    }

    true
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let corpus_path = args
        .get(1)
        .map(Path::new)
        .unwrap_or_else(|| Path::new("../../corpus/expert_easy.txt"));

    let entries = load_corpus(corpus_path);
    assert!(!entries.is_empty(), "corpus is empty");

    // Warmup
    let warmup = entries.len().min(50);
    for entry in &entries[..warmup] {
        let _ = solve_board(entry);
    }

    // Timed batch
    let mut won = 0usize;
    let mut won_ns = 0u128;
    let t0 = Instant::now();
    for entry in &entries {
        let bt0 = Instant::now();
        if solve_board(entry) {
            won_ns += bt0.elapsed().as_nanos();
            won += 1;
        }
    }
    let elapsed = t0.elapsed();
    let us_per_board = elapsed.as_secs_f64() * 1e6 / entries.len() as f64;
    let us_per_won = if won > 0 {
        (won_ns as f64 / 1000.0) / won as f64
    } else {
        0.0
    };
    println!(
        "[starwort-minesweeprs] {} boards ({} won) in {:.2?} ({:.2} us/board, {:.2} us/won)",
        entries.len(),
        won,
        elapsed,
        us_per_board,
        us_per_won
    );
}
