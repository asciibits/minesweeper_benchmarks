# Minesweeper Solver Benchmarks

Cross-language benchmark suite comparing `minesweeper_solver` against other open-source Minesweeper solvers on a shared pre-generated corpus.

## Directory Layout

- `corpus/` — Generated board suites (`expert_easy.txt`).
- `solvers/` — Third-party solver clones (`Minesweeper`, `puzzles`, etc.).
- `harnesses/minesweeper_solver/` — Native Rust corpus generator & benchmark harness.
- `harnesses/davidnhill_minesweeper/` — Java harness for `DavidNHill/Minesweeper`.
- `harnesses/sgtatham_mines/` — C harness for Simon Tatham's `mines.c`.
- `harnesses/starwort_minesweeprs/` — Rust harness for `Starwort/minesweeprs`.

## Corpus Format

Each line in `corpus/expert_easy.txt` represents one board:
```text
<width> <height> <mine_count> <start_x> <start_y> <mx0>,<my0> <mx1>,<my1> ...
```

## Quick Start

```bash
./run_all.sh
```
