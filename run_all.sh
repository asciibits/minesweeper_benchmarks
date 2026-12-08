#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CORPUS="$ROOT_DIR/corpus/expert_easy.txt"
SOLVERS_DIR="$ROOT_DIR/solvers"
RUN_STARWORT="${RUN_STARWORT:-0}"

for arg in "$@"; do
    case "$arg" in
        --all|--starwort) RUN_STARWORT=1 ;;
    esac
done

ensure_repo() {
    local dir="$1"
    local url="$2"
    if [ ! -d "$dir" ]; then
        echo "Cloning $url into $dir..."
        mkdir -p "$SOLVERS_DIR"
        git clone --depth 1 "$url" "$dir"
    fi
}

ensure_repo "$SOLVERS_DIR/Minesweeper" "https://github.com/DavidNHill/Minesweeper.git"
ensure_repo "$SOLVERS_DIR/puzzles" "https://git.tartarus.org/simon/puzzles.git"
if [ "$RUN_STARWORT" = "1" ]; then
    ensure_repo "$SOLVERS_DIR/minesweeprs" "https://github.com/Starwort/minesweeprs.git"
fi

if [ ! -f "$CORPUS" ]; then
    echo "Generating corpus..."
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate "$CORPUS" 5000)
fi

ROWS=()

add_row() {
    local solver="$1"
    local lang="$2"
    local line="$3"

    local boards="?" won="?" total="?" avg="?"
    if [[ "$line" =~ ([0-9]+)\ boards\ \(([0-9]+)\ won\)\ in\ ([^[:space:]]+)\ \(([^[:space:]]+)\ us/board\) ]]; then
        boards="${BASH_REMATCH[1]}"
        won="${BASH_REMATCH[2]}"
        total="${BASH_REMATCH[3]}"
        avg="${BASH_REMATCH[4]} us"
    elif [[ "$line" =~ ([0-9]+)\ boards\ in\ ([^[:space:]]+)\ \(([^[:space:]]+)\ us/board\) ]]; then
        boards="${BASH_REMATCH[1]}"
        won="$boards"
        total="${BASH_REMATCH[2]}"
        avg="${BASH_REMATCH[3]} us"
    fi

    ROWS+=("$(printf "| %-24s | %-10s | %11s | %10s | %12s |" "$solver" "$lang" "$won / $boards" "$total" "$avg")")
}

# 1. minesweeper_solver (Rust)
(cd "$ROOT_DIR/harnesses/minesweeper_solver" && RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=thin cargo build --release --quiet)
RUST_OUT="$("$ROOT_DIR/harnesses/minesweeper_solver/target/release/minesweeper_bench" bench "$CORPUS")"
add_row "minesweeper_solver" "Rust" "$RUST_OUT"

# 2. DavidNHill/Minesweeper (Java)
if command -v javac >/dev/null 2>&1 && command -v java >/dev/null 2>&1 && [ -d "$ROOT_DIR/solvers/Minesweeper" ]; then
    JAVA_OUT="$ROOT_DIR/harnesses/davidnhill_minesweeper/out"
    JAVA_SRC_DIRS=(
        "$ROOT_DIR/solvers/Minesweeper/Asynchronous/src"
        "$ROOT_DIR/solvers/Minesweeper/MinesweeperGameState/src"
        "$ROOT_DIR/solvers/Minesweeper/MineSweeperSolver/src"
        "$ROOT_DIR/harnesses/davidnhill_minesweeper/src"
    )
    if [ ! -f "$JAVA_OUT/Main.class" ] || [ -n "$(find "${JAVA_SRC_DIRS[@]}" -name "*.java" -newer "$JAVA_OUT/Main.class" -print -quit)" ]; then
        echo "Compiling DavidNHill/Minesweeper (Java)..."
        mkdir -p "$JAVA_OUT"
        javac -nowarn -d "$JAVA_OUT" $(find "${JAVA_SRC_DIRS[@]}" -name "*.java") 2> >(grep -v '^Picked up _JAVA_OPTIONS:' >&2)
    fi
    JAVA_RES="$(java -Xms256m -Xmx512m -XX:+UseParallelGC -cp "$JAVA_OUT" Main "$CORPUS" 2> >(grep -v '^Picked up _JAVA_OPTIONS:' >&2) | tail -n 1)"
    add_row "DavidNHill/Minesweeper" "Java" "$JAVA_RES"
else
    echo "Skipping DavidNHill/Minesweeper harness (javac/java or solvers/Minesweeper not found)" >&2
fi

# 3. Simon Tatham mines.c (C)
if command -v gcc >/dev/null 2>&1 && [ -d "$ROOT_DIR/solvers/puzzles" ]; then
    C_OUT="$ROOT_DIR/harnesses/sgtatham_mines/build"
    C_BIN="$C_OUT/mines_bench"
    if [ ! -f "$C_BIN" ] || [ "$ROOT_DIR/harnesses/sgtatham_mines/main.c" -nt "$C_BIN" ] || \
        [ -n "$(find "$ROOT_DIR/solvers/puzzles" -maxdepth 1 \( -name "*.c" -o -name "*.h" \) -newer "$C_BIN" -print -quit)" ]; then
        echo "Compiling Simon Tatham mines.c (C)..."
        mkdir -p "$C_OUT"
        gcc -O3 -march=native -flto -w -I "$ROOT_DIR/solvers/puzzles" \
            "$ROOT_DIR/harnesses/sgtatham_mines/main.c" \
            "$ROOT_DIR/solvers/puzzles/malloc.c" \
            "$ROOT_DIR/solvers/puzzles/misc.c" \
            "$ROOT_DIR/solvers/puzzles/random.c" \
            "$ROOT_DIR/solvers/puzzles/tree234.c" \
            "$ROOT_DIR/solvers/puzzles/dsf.c" \
            "$ROOT_DIR/solvers/puzzles/grid.c" \
            "$ROOT_DIR/solvers/puzzles/hat.c" \
            "$ROOT_DIR/solvers/puzzles/spectre.c" \
            "$ROOT_DIR/solvers/puzzles/penrose.c" \
            "$ROOT_DIR/solvers/puzzles/penrose-legacy.c" \
            "$ROOT_DIR/solvers/puzzles/midend.c" \
            "$ROOT_DIR/solvers/puzzles/version.c" \
            "$ROOT_DIR/solvers/puzzles/nullfe.c" \
            -lm -o "$C_BIN"
    fi
    C_RES="$("$C_BIN" "$CORPUS" | tail -n 1)"
    add_row "Simon Tatham mines.c" "C (-O3)" "$C_RES"
else
    echo "Skipping Simon Tatham mines.c harness (gcc or solvers/puzzles not found)" >&2
fi

# 4. Starwort/minesweeprs (Rust, optional - pass --starwort or --all to include)
if [ "$RUN_STARWORT" = "1" ]; then
    if [ -d "$ROOT_DIR/solvers/minesweeprs" ]; then
        (cd "$ROOT_DIR/harnesses/starwort_minesweeprs" && RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=thin cargo build --release --quiet)
        STARWORT_RES="$("$ROOT_DIR/harnesses/starwort_minesweeprs/target/release/starwort_minesweeprs_bench" "$CORPUS" | tail -n 1)"
        add_row "Starwort/minesweeprs" "Rust" "$STARWORT_RES"
    else
        echo "Skipping Starwort/minesweeprs harness (solvers/minesweeprs not found)" >&2
    fi
else
    echo "Skipping Starwort/minesweeprs (pass --starwort or --all to include)" >&2
fi

echo ""
printf "| %-24s | %-10s | %-11s | %-10s | %-12s |\n" "Solver" "Language" "Won" "Total Time" "Avg / Board"
printf "| %-24s | %-10s | %11s | %10s | %12s |\n" "------------------------" "----------" "-----------" "----------" "------------"
for row in "${ROWS[@]}"; do
    echo "$row"
done
