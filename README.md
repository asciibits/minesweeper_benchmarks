# Minesweeper Solver Benchmarks

Cross-language benchmark suite comparing open-source Minesweeper solvers on shared pre-generated data sets.

Interactive sortable results: **<https://asciibits.github.io/minesweeper_benchmarks/>**

## Data Sets

These data sets were all generated with [minesweeper_solver](https://github.com/asciibits/minesweeper_solver) using its `Board Hunting` capabilities. ([implementation](https://github.com/asciibits/minesweeper_benchmarks/blob/main/harnesses/minesweeper_solver/src/main.rs#L19))

- **`expert_easy`** (`30×16×99`, 1,000 boards) — 100% deterministically solvable without guessing.
- **`expert_hard_ng`** (`30×16×99`, 200 boards) — 100% solvable without guessing, requiring deeper multi-cell / coupled-component logic.
- **`expert_rand_zero`** (`30×16×99`, 1,000 boards) — Uniformly random boards with a guaranteed zero-area (3×3 mine-free) first click.
- **`expert_rand_safe`** (`30×16×99`, 1,000 boards) — Uniformly random boards with a guaranteed-safe (single-cell mine-free) first click.
- **`beginner`** (`9×9×10`, 1,000 boards) — Uniformly random Beginner boards with a zero-area first click.
- **`intermed`** (`16×16×40`, 1,000 boards) — Uniformly random Intermediate boards with a zero-area first click.
- **`large_50`** (`50×50×500`, 200 boards) — Uniformly random large boards with a zero-area first click, testing frontier and board-size scaling.
- **`expert_dense`** (`30×16×125`, 200 boards) — High-density Expert boards hunted with limited guesses required, stressing coupled-component enumeration and endgame deduction.

## Solvers

- **[asciibits/minesweeper_solver](https://github.com/asciibits/minesweeper_solver)** (Rust) — *Author: Larry Sanderson (asciibits - author of this package)*. High-performance Minesweeper solver and board hunter (`BoardHunter`) designed for fast deterministic deduction, probability calculation, and generating no-guess / difficulty-targeted playable boards.
- **[DavidNHill/Minesweeper](https://github.com/DavidNHill/Minesweeper)** (Java) — *Author: DavidNHill*. Full-featured Minesweeper player and probability/CSP analyzer aimed at achieving maximum win rates on standard and custom boards.
- **[Simon Tatham's `mines.c`](https://www.chiark.greenend.org.uk/~sgtatham/puzzles/)** (C) — *Author: Simon Tatham*. The Minesweeper implementation from Simon Tatham's Portable Puzzle Collection; its deterministic `minesolve` routine was built to generate guaranteed-solvable (no-guess) boards.
- **[Starwort/minesweeprs](https://github.com/Starwort/minesweeprs)** (Rust, optional via `--starwort` / `--all`) — *Author: Starwort*. Rust port of `@mrgriscom`'s advanced Minesweeper probability/CSP solver algorithm.
- **[jesper-olsen/minesweeper-rs](https://github.com/jesper-olsen/minesweeper-rs)** (Rust, optional via `--jesper` / `--all`) — *Author: jesper-olsen*. Terminal-based Minesweeper game and engine featuring an iterative-scaling probability solver.
- **`Tiny AI deterministic`** (C++20) — Minimal local baseline implementing single-point + coupled-pair subset reduction without probability guessing.

## Quick Start

```bash
./run_all.sh
```

Pass `--starwort`, `--jesper`, or `--all` to include the slower optional Rust solvers.
