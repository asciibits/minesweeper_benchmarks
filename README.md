# Minesweeper Solver Benchmarks

Cross-language benchmark suite comparing `minesweeper_solver` against other open-source Minesweeper solvers on shared pre-generated corpora.

## Solvers

- **[minesweeper_solver](https://github.com/asciibits/minesweeper_solver)** (Rust) — *Author: asciibits*. High-performance Minesweeper solver and board hunter (`BoardHunter`) designed for fast deterministic deduction, probability calculation, and generating no-guess / difficulty-targeted playable boards.
- **[DavidNHill/Minesweeper](https://github.com/DavidNHill/Minesweeper)** (Java) — *Author: DavidNHill*. Full-featured Minesweeper player and probability/CSP analyzer aimed at achieving maximum win rates on standard and custom boards.
- **[Simon Tatham's `mines.c`](https://git.tartarus.org/simon/puzzles.git)** (C) — *Author: Simon Tatham*. The Minesweeper implementation from Simon Tatham's Portable Puzzle Collection; its deterministic `minesolve` routine was built to generate guaranteed-solvable (no-guess) boards.
- **[Starwort/minesweeprs](https://github.com/Starwort/minesweeprs)** (Rust, optional via `--starwort` / `--all`) — *Author: Starwort*. Rust port of `@mrgriscom`'s advanced Minesweeper probability/CSP solver algorithm.
- **[jesper-olsen/minesweeper-rs](https://github.com/jesper-olsen/minesweeper-rs)** (Rust, optional via `--jesper` / `--all`) — *Author: jesper-olsen*. Terminal-based Minesweeper game and engine featuring an iterative-scaling probability solver.
- **`cpp_deterministic`** (C++20) — Minimal local baseline implementing single-point + coupled-pair subset reduction without probability guessing.

## Benchmark Results

*(Note: GitHub Flavored Markdown does not support client-side sortable tables natively.)*

| Corpus           | Solver                   | Won         | Win %  | Total Time | Avg / Board  | Avg / Won    |
| ---------------- | ------------------------ | ----------- | ------ | ---------- | ------------ | ------------ |
| expert_easy      | minesweeper_solver       | 1000 / 1000 | 100.0% |    21.30ms |     21.30 us |     21.29 us |
| expert_easy      | DavidNHill/Minesweeper   | 1000 / 1000 | 100.0% |      0.70s |    697.49 us |    697.20 us |
| expert_easy      | Simon Tatham mines.c     | 1000 / 1000 | 100.0% |   222.76ms |    222.76 us |    222.70 us |
| expert_easy      | cpp_deterministic        |  427 / 1000 |  42.7% |    63.39ms |     63.39 us |     96.21 us |
| expert_hard_ng   | minesweeper_solver       |   200 / 200 | 100.0% |     4.68ms |     23.42 us |     23.41 us |
| expert_hard_ng   | DavidNHill/Minesweeper   |   200 / 200 | 100.0% |      0.16s |    794.90 us |    794.45 us |
| expert_hard_ng   | Simon Tatham mines.c     |   195 / 200 |  97.5% |    44.59ms |    222.96 us |    223.82 us |
| expert_hard_ng   | cpp_deterministic        |    41 / 200 |  20.5% |    11.61ms |     58.06 us |     86.36 us |
| expert_rand_zero | minesweeper_solver       |  486 / 1000 |  48.6% |    45.81ms |     45.81 us |     45.05 us |
| expert_rand_zero | DavidNHill/Minesweeper   |  494 / 1000 |  49.4% |      4.63s |   4626.77 us |   4456.99 us |
| expert_rand_zero | Simon Tatham mines.c     |  113 / 1000 |  11.3% |   154.49ms |    154.49 us |    219.61 us |
| expert_rand_zero | cpp_deterministic        |   31 / 1000 |   3.1% |    45.63ms |     45.63 us |     92.94 us |
| expert_rand_safe | minesweeper_solver       |  364 / 1000 |  36.4% |    36.18ms |     36.18 us |     52.03 us |
| expert_rand_safe | DavidNHill/Minesweeper   |  353 / 1000 |  35.3% |      4.40s |   4403.27 us |   5051.63 us |
| expert_rand_safe | Simon Tatham mines.c     |   23 / 1000 |   2.3% |    30.82ms |     30.82 us |    245.33 us |
| expert_rand_safe | cpp_deterministic        |    7 / 1000 |   0.7% |    11.64ms |     11.64 us |    147.71 us |
| beginner         | minesweeper_solver       |  958 / 1000 |  95.8% |     5.53ms |      5.53 us |      5.43 us |
| beginner         | DavidNHill/Minesweeper   |  972 / 1000 |  97.2% |      0.20s |    196.07 us |    155.04 us |
| beginner         | Simon Tatham mines.c     |  895 / 1000 |  89.5% |    27.67ms |     27.67 us |     28.44 us |
| beginner         | cpp_deterministic        |  814 / 1000 |  81.4% |     5.15ms |      5.15 us |      5.13 us |
| intermed         | minesweeper_solver       |  873 / 1000 |  87.3% |    13.58ms |     13.58 us |     13.25 us |
| intermed         | DavidNHill/Minesweeper   |  877 / 1000 |  87.7% |      0.69s |    691.00 us |    604.11 us |
| intermed         | Simon Tatham mines.c     |  687 / 1000 |  68.7% |    93.14ms |     93.14 us |    101.11 us |
| intermed         | cpp_deterministic        |  525 / 1000 |  52.5% |    26.41ms |     26.41 us |     28.76 us |
| large_50         | minesweeper_solver       |    58 / 200 |  29.0% |    50.69ms |    253.47 us |    567.41 us |
| large_50         | DavidNHill/Minesweeper   |    65 / 200 |  32.5% |      2.13s |  10669.45 us |  11177.03 us |
| large_50         | Simon Tatham mines.c     |    12 / 200 |   6.0% |   328.21ms |   1641.03 us |   1951.51 us |
| large_50         | cpp_deterministic        |     6 / 200 |   3.0% |   152.37ms |    761.83 us |   1213.15 us |
| expert_dense     | minesweeper_solver       |   141 / 200 |  70.5% |     6.55ms |     32.76 us |     33.98 us |
| expert_dense     | DavidNHill/Minesweeper   |   124 / 200 |  62.0% |      0.61s |   3030.22 us |   3399.76 us |
| expert_dense     | Simon Tatham mines.c     |    22 / 200 |  11.0% |    37.08ms |    185.38 us |    224.16 us |
| expert_dense     | cpp_deterministic        |     0 / 200 |   0.0% |     9.60ms |     48.01 us |      0.00 us |

## Quick Start

```bash
./run_all.sh
```

Pass `--starwort`, `--jesper`, or `--all` to include the slower optional Rust solvers.
