# Minesweeper Solver Benchmarks

Cross-language benchmark suite comparing `minesweeper_solver` against other open-source Minesweeper solvers on a shared pre-generated corpus.

## Directory Layout

- `corpus/` — Generated board suites (`expert_easy.txt`).
- `solvers/` — Third-party solver clones/submodules (`DavidNHill/Minesweeper`, `DavidNHill/JSMinesweeper`, etc.).
- `harnesses/rust/` — Native Rust corpus generator & benchmark harness.
- `harnesses/java/` — Java harness (for JVM warmup + `System.nanoTime()`).
- `harnesses/js/` — Node.js harness (for V8 warmup + `performance.now()`).
- `harnesses/python/` — Python harness.

## Corpus Format

Each line in `corpus/expert_easy.txt` represents one board:
```text
<width> <height> <mine_count> <start_x> <start_y> <mx0>,<my0> <mx1>,<my1> ...
```

## Quick Start

```bash
./run_all.sh
```
