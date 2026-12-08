#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CORPUS_EASY="$ROOT_DIR/corpus/expert_easy.txt"
CORPUS_HARD_NG="$ROOT_DIR/corpus/expert_hard_noguess.txt"
CORPUS_RAND_ZERO="$ROOT_DIR/corpus/expert_random_zero.txt"
CORPUS_RAND_SAFE="$ROOT_DIR/corpus/expert_random_safe.txt"
CORPUS_BEGINNER="$ROOT_DIR/corpus/beginner.txt"
CORPUS_INTERMED="$ROOT_DIR/corpus/intermediate.txt"
CORPUS_LARGE="$ROOT_DIR/corpus/large_50x50.txt"
CORPUS_DENSE="$ROOT_DIR/corpus/expert_dense_125.txt"
SOLVERS_DIR="$ROOT_DIR/solvers"
RUN_ASCIIBITS="${RUN_ASCIIBITS:-1}"
RUN_DAVIDNHILL="${RUN_DAVIDNHILL:-1}"
RUN_TATHAM="${RUN_TATHAM:-1}"
RUN_STARWORT="${RUN_STARWORT:-0}"
RUN_JESPER="${RUN_JESPER:-0}"
RUN_TINYAI="${RUN_TINYAI:-1}"
UPDATE_JSON=0

set_all_solvers() {
    local v="$1"
    RUN_ASCIIBITS="$v"
    RUN_DAVIDNHILL="$v"
    RUN_TATHAM="$v"
    RUN_STARWORT="$v"
    RUN_JESPER="$v"
    RUN_TINYAI="$v"
}

enable_solver() {
    case "$1" in
        asciibits) RUN_ASCIIBITS=1 ;;
        davidnhill) RUN_DAVIDNHILL=1 ;;
        tatham) RUN_TATHAM=1 ;;
        starwort) RUN_STARWORT=1 ;;
        jesper) RUN_JESPER=1 ;;
        tinyai) RUN_TINYAI=1 ;;
        *) echo "Unknown solver: $1" >&2; exit 1 ;;
    esac
}

usage() {
    cat <<'EOF'
Usage: ./run_all.sh [OPTIONS]

Solver selection (default: asciibits, davidnhill, tatham, tinyai):
  --all                 Enable all solvers (including starwort and jesper)
  --none                Disable all solvers (useful before --<solver>)
  --only <solver>       Run only the specified solver
  --only=<solver>       Same as --only <solver>
  --<solver>            Enable a solver
  --no-<solver>         Disable a solver

Available <solver> names:
  asciibits             asciibits/minesweeper_solver (Rust)
  davidnhill            DavidNHill/Minesweeper (Java)
  tatham                Simon Tatham mines.c (C)
  starwort              Starwort/minesweeprs (Rust, slow)
  jesper                jesper-olsen/minesweeper (Rust, slow)
  tinyai                Tiny AI deterministic (C++20)

Other options:
  --update-json         Update docs/data.json with this run's results (preserving others)
  -h, --help            Show this help message and exit
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --all) set_all_solvers 1 ;;
        --none) set_all_solvers 0 ;;
        --only)
            shift
            [ $# -gt 0 ] || { echo "--only requires a solver name" >&2; exit 1; }
            set_all_solvers 0
            enable_solver "$1"
            ;;
        --only=*)
            set_all_solvers 0
            enable_solver "${1#--only=}"
            ;;
        --asciibits) RUN_ASCIIBITS=1 ;;
        --no-asciibits) RUN_ASCIIBITS=0 ;;
        --davidnhill) RUN_DAVIDNHILL=1 ;;
        --no-davidnhill) RUN_DAVIDNHILL=0 ;;
        --tatham) RUN_TATHAM=1 ;;
        --no-tatham) RUN_TATHAM=0 ;;
        --starwort) RUN_STARWORT=1 ;;
        --no-starwort) RUN_STARWORT=0 ;;
        --jesper) RUN_JESPER=1 ;;
        --no-jesper) RUN_JESPER=0 ;;
        --tinyai) RUN_TINYAI=1 ;;
        --no-tinyai) RUN_TINYAI=0 ;;
        --update-json) UPDATE_JSON=1 ;;
        *) echo "Unknown option: $1" >&2; exit 1 ;;
    esac
    shift
done

ensure_repo() {
    local dir="$1"
    local url="$2"
    if [ ! -d "$dir" ]; then
        echo "Downloading $url into $dir..." >&2
        mkdir -p "$SOLVERS_DIR"
        git clone --depth 1 "$url" "$dir"
    else
        echo "Updating $dir..." >&2
        git -C "$dir" pull --ff-only --quiet
    fi
}

ensure_repo "$SOLVERS_DIR/minesweeper_solver" "https://github.com/asciibits/minesweeper_solver.git"
if [ "$RUN_DAVIDNHILL" = "1" ]; then
    ensure_repo "$SOLVERS_DIR/Minesweeper" "https://github.com/DavidNHill/Minesweeper.git"
fi
if [ "$RUN_TATHAM" = "1" ]; then
    ensure_repo "$SOLVERS_DIR/puzzles" "https://git.tartarus.org/simon/puzzles.git"
fi
if [ "$RUN_JESPER" = "1" ]; then
    ensure_repo "$SOLVERS_DIR/minesweeper-rs" "https://github.com/jesper-olsen/minesweeper-rs.git"
fi
if [ "$RUN_STARWORT" = "1" ]; then
    ensure_repo "$SOLVERS_DIR/minesweeprs" "https://github.com/Starwort/minesweeprs.git"
fi

if [ ! -f "$CORPUS_EASY" ]; then
    echo "Generating corpus (expert_easy, 1000)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate "$CORPUS_EASY" 1000 easy)
fi
if [ ! -f "$CORPUS_HARD_NG" ]; then
    echo "Generating corpus (expert_hard_noguess, 200)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate "$CORPUS_HARD_NG" 200 hard_noguess)
fi
if [ ! -f "$CORPUS_RAND_ZERO" ]; then
    echo "Generating corpus (expert_random_zero, 1000)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate_random "$CORPUS_RAND_ZERO" 1000 zero 30 16 99)
fi
if [ ! -f "$CORPUS_RAND_SAFE" ]; then
    echo "Generating corpus (expert_random_safe, 1000)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate_random "$CORPUS_RAND_SAFE" 1000 safe 30 16 99)
fi
if [ ! -f "$CORPUS_BEGINNER" ]; then
    echo "Generating corpus (beginner, 1000)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate_random "$CORPUS_BEGINNER" 1000 zero 9 9 10)
fi
if [ ! -f "$CORPUS_INTERMED" ]; then
    echo "Generating corpus (intermediate, 1000)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate_random "$CORPUS_INTERMED" 1000 zero 16 16 40)
fi
if [ ! -f "$CORPUS_LARGE" ]; then
    echo "Generating corpus (large_50x50, 200)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate_random "$CORPUS_LARGE" 200 zero 50 50 500)
fi
if [ ! -f "$CORPUS_DENSE" ]; then
    echo "Generating corpus (expert_dense_125, 200)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && cargo run --release -- generate "$CORPUS_DENSE" 200 dense)
fi

CORPUSES=(
    "expert_easy:$CORPUS_EASY"
    "expert_hard_ng:$CORPUS_HARD_NG"
    "expert_rand_zero:$CORPUS_RAND_ZERO"
    "expert_rand_safe:$CORPUS_RAND_SAFE"
    "beginner:$CORPUS_BEGINNER"
    "intermed:$CORPUS_INTERMED"
    "large_50:$CORPUS_LARGE"
    "expert_dense:$CORPUS_DENSE"
)

ROWS=()
JSON_ROWS=()

add_row() {
    local corpus_name="$1"
    local solver="$2"
    local lang="$3"
    local line="$4"

    local boards="?" won="?" total="?" avg="?" avg_won="?" win_pct="?"
    if [[ "$line" =~ ([0-9]+)\ boards\ \(([0-9]+)\ won\)\ in\ ([^[:space:]]+)\ \(([^[:space:]]+)\ us/board,\ ([^[:space:]]+)\ us/won\) ]]; then
        boards="${BASH_REMATCH[1]}"
        won="${BASH_REMATCH[2]}"
        total="${BASH_REMATCH[3]}"
        avg="${BASH_REMATCH[4]} us"
        avg_won="${BASH_REMATCH[5]} us"
        win_pct="$(awk "BEGIN { printf \"%.1f%%\", ($won * 100.0) / $boards }")"
    elif [[ "$line" =~ ([0-9]+)\ boards\ \(([0-9]+)\ won\)\ in\ ([^[:space:]]+)\ \(([^[:space:]]+)\ us/board\) ]]; then
        boards="${BASH_REMATCH[1]}"
        won="${BASH_REMATCH[2]}"
        total="${BASH_REMATCH[3]}"
        avg="${BASH_REMATCH[4]} us"
        win_pct="$(awk "BEGIN { printf \"%.1f%%\", ($won * 100.0) / $boards }")"
    elif [[ "$line" =~ ([0-9]+)\ boards\ in\ ([^[:space:]]+)\ \(([^[:space:]]+)\ us/board\) ]]; then
        boards="${BASH_REMATCH[1]}"
        won="$boards"
        total="${BASH_REMATCH[2]}"
        avg="${BASH_REMATCH[3]} us"
        win_pct="100.0%"
    fi

    ROWS+=("$(printf "| %-16s | %-24s | %11s | %6s | %10s | %12s | %12s |" "$corpus_name" "$solver" "$won / $boards" "$win_pct" "$total" "$avg" "$avg_won")")
    local avg_num="${avg% us}"
    local avg_won_num="${avg_won% us}"
    [ "$avg_num" = "?" ] && avg_num="0"
    [ "$avg_won_num" = "?" ] && avg_won_num="0"
    local win_num="${win_pct%\%}"
    [ "$win_num" = "?" ] && win_num="0"
    JSON_ROWS+=("{\"corpus\":\"$corpus_name\",\"solver\":\"$solver\",\"won\":$won,\"boards\":$boards,\"winPct\":$win_num,\"total\":\"$total\",\"avgBoard\":$avg_num,\"avgWon\":$avg_won_num}")
}

# 1. minesweeper_solver (Rust)
if [ "$RUN_ASCIIBITS" = "1" ]; then
    echo "Compiling minesweeper_solver (Rust)..." >&2
    (cd "$ROOT_DIR/harnesses/minesweeper_solver" && RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=thin cargo build --release --quiet)
    for entry in "${CORPUSES[@]}"; do
        cname="${entry%%:*}"
        cpath="${entry#*:}"
        echo "Running minesweeper_solver (Rust) [$cname]..." >&2
        RUST_OUT="$("$ROOT_DIR/harnesses/minesweeper_solver/target/release/minesweeper_bench" bench "$cpath")"
        add_row "$cname" "asciibits/minesweeper_solver" "Rust" "$RUST_OUT"
    done
fi

# 2. DavidNHill/Minesweeper (Java)
if [ "$RUN_DAVIDNHILL" = "1" ] && command -v javac >/dev/null 2>&1 && command -v java >/dev/null 2>&1 && [ -d "$ROOT_DIR/solvers/Minesweeper" ]; then
    JAVA_OUT="$ROOT_DIR/harnesses/davidnhill_minesweeper/out"
    JAVA_SRC_DIRS=(
        "$ROOT_DIR/solvers/Minesweeper/Asynchronous/src"
        "$ROOT_DIR/solvers/Minesweeper/MinesweeperGameState/src"
        "$ROOT_DIR/solvers/Minesweeper/MineSweeperSolver/src"
        "$ROOT_DIR/harnesses/davidnhill_minesweeper/src"
    )
    if [ ! -f "$JAVA_OUT/Main.class" ] || [ -n "$(find "${JAVA_SRC_DIRS[@]}" -name "*.java" -newer "$JAVA_OUT/Main.class" -print -quit)" ]; then
        echo "Compiling DavidNHill/Minesweeper (Java)..." >&2
        mkdir -p "$JAVA_OUT"
        javac -nowarn -d "$JAVA_OUT" $(find "${JAVA_SRC_DIRS[@]}" -name "*.java") 2> >(grep -v '^Picked up _JAVA_OPTIONS:' >&2)
    fi
    for entry in "${CORPUSES[@]}"; do
        cname="${entry%%:*}"
        cpath="${entry#*:}"
        echo "Running DavidNHill/Minesweeper (Java) [$cname]..." >&2
        JAVA_RES="$(java -Xms256m -Xmx512m -XX:+UseParallelGC -cp "$JAVA_OUT" Main "$cpath" 2> >(grep -v '^Picked up _JAVA_OPTIONS:' >&2) | tail -n 1)"
        add_row "$cname" "DavidNHill/Minesweeper" "Java" "$JAVA_RES"
    done
else
    echo "Skipping DavidNHill/Minesweeper harness (javac/java or solvers/Minesweeper not found)" >&2
fi

# 3. Simon Tatham mines.c (C)
if [ "$RUN_TATHAM" = "1" ] && command -v gcc >/dev/null 2>&1 && [ -d "$ROOT_DIR/solvers/puzzles" ]; then
    C_OUT="$ROOT_DIR/harnesses/sgtatham_mines/build"
    C_BIN="$C_OUT/mines_bench"
    if [ ! -f "$C_BIN" ] || [ "$ROOT_DIR/harnesses/sgtatham_mines/main.c" -nt "$C_BIN" ] || \
        [ -n "$(find "$ROOT_DIR/solvers/puzzles" -maxdepth 1 \( -name "*.c" -o -name "*.h" \) -newer "$C_BIN" -print -quit)" ]; then
        echo "Compiling Simon Tatham mines.c (C)..." >&2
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
    for entry in "${CORPUSES[@]}"; do
        cname="${entry%%:*}"
        cpath="${entry#*:}"
        echo "Running Simon Tatham mines.c (C) [$cname]..." >&2
        C_RES="$("$C_BIN" "$cpath" | tail -n 1)"
        add_row "$cname" "Simon Tatham mines.c" "C" "$C_RES"
    done
else
    echo "Skipping Simon Tatham mines.c harness (gcc or solvers/puzzles not found)" >&2
fi

# 4. Starwort/minesweeprs (Rust, optional - pass --starwort or --all to include)
if [ "$RUN_STARWORT" = "1" ]; then
    if [ -d "$ROOT_DIR/solvers/minesweeprs" ]; then
        echo "Compiling Starwort/minesweeprs (Rust)..." >&2
        (cd "$ROOT_DIR/harnesses/starwort_minesweeprs" && RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=thin cargo build --release --quiet)
        for entry in "${CORPUSES[@]}"; do
            cname="${entry%%:*}"
            cpath="${entry#*:}"
            echo "Running Starwort/minesweeprs (Rust) [$cname]..." >&2
            STARWORT_RES="$("$ROOT_DIR/harnesses/starwort_minesweeprs/target/release/starwort_minesweeprs_bench" "$cpath" | tail -n 1)"
            add_row "$cname" "Starwort/minesweeprs" "Rust" "$STARWORT_RES"
        done
    else
        echo "Skipping Starwort/minesweeprs harness (solvers/minesweeprs not found)" >&2
    fi
else
    echo "Skipping Starwort/minesweeprs (pass --starwort or --all to include)" >&2
fi

# 5. jesper-olsen/minesweeper-rs (Rust, optional - pass --jesper or --all to include)
if [ "$RUN_JESPER" = "1" ]; then
    if [ -d "$ROOT_DIR/solvers/minesweeper-rs" ]; then
        echo "Compiling jesper-olsen/minesweeper-rs (Rust)..." >&2
        (cd "$ROOT_DIR/harnesses/minesweeper_rs" && RUSTFLAGS="-C target-cpu=native" CARGO_PROFILE_RELEASE_LTO=thin cargo build --release --quiet)
        for entry in "${CORPUSES[@]}"; do
            cname="${entry%%:*}"
            cpath="${entry#*:}"
            echo "Running jesper-olsen/minesweeper-rs (Rust) [$cname]..." >&2
            RS_RES="$("$ROOT_DIR/harnesses/minesweeper_rs/target/release/minesweeper_rs_bench" "$cpath" | tail -n 1)"
            add_row "$cname" "jesper-olsen/minesweeper" "Rust" "$RS_RES"
        done
    else
        echo "Skipping jesper-olsen/minesweeper-rs harness (solvers/minesweeper-rs not found)" >&2
    fi
else
    echo "Skipping jesper-olsen/minesweeper-rs (pass --jesper or --all to include)" >&2
fi

# 6. Minimal C++20 deterministic baseline
if [ "$RUN_TINYAI" = "1" ] && command -v g++ >/dev/null 2>&1; then
    CPP_OUT="$ROOT_DIR/harnesses/cpp_deterministic/build"
    CPP_BIN="$CPP_OUT/cpp_bench"
    if [ ! -f "$CPP_BIN" ] || [ "$ROOT_DIR/harnesses/cpp_deterministic/main.cpp" -nt "$CPP_BIN" ]; then
        echo "Compiling cpp_deterministic (C++20)..." >&2
        mkdir -p "$CPP_OUT"
        g++ -O3 -std=c++20 -march=native -flto "$ROOT_DIR/harnesses/cpp_deterministic/main.cpp" -o "$CPP_BIN"
    fi
    for entry in "${CORPUSES[@]}"; do
        cname="${entry%%:*}"
        cpath="${entry#*:}"
        echo "Running cpp_deterministic (C++20) [$cname]..." >&2
        CPP_RES="$("$CPP_BIN" "$cpath" | tail -n 1)"
        add_row "$cname" "Tiny AI deterministic" "C++20" "$CPP_RES"
    done
else
    echo "Skipping cpp_deterministic harness (g++ not found)" >&2
fi

echo ""
printf "| %-16s | %-24s | %-11s | %-6s | %-10s | %-12s | %-12s |\n" "Dataset" "Solver" "Won" "Win %" "Total Time" "Avg / Board" "Avg / Won"
printf "| %-16s | %-24s | %11s | %6s | %10s | %12s | %12s |\n" "----------------" "------------------------" "-----------" "------" "----------" "------------" "------------"
for entry in "${CORPUSES[@]}"; do
    cname="${entry%%:*}"
    for row in "${ROWS[@]}"; do
        if [[ "$row" == "| $cname "* ]]; then
            echo "$row"
        fi
    done
done

if [ "$UPDATE_JSON" = "1" ] && [ ${#JSON_ROWS[@]} -gt 0 ]; then
    DATA_JSON="$ROOT_DIR/docs/data.json"
    NEW_JSON="$(printf '%s\n' "${JSON_ROWS[@]}")"
    python3 - "$DATA_JSON" "$NEW_JSON" <<'PYEOF'
import json, os, platform, sys

path = sys.argv[1]
new_lines = [line for line in sys.argv[2].splitlines() if line.strip()]
new_rows = [json.loads(line) for line in new_lines]

cpu = platform.processor() or "unknown"
try:
    with open("/proc/cpuinfo", "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
except OSError:
    pass

os_name = platform.system()
try:
    with open("/etc/os-release", "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("PRETTY_NAME="):
                os_name = line.split("=", 1)[1].strip().strip('"')
                break
except OSError:
    pass

with open(path, "r", encoding="utf-8") as f:
    doc = json.load(f)

doc["system"] = {
    "cpu": cpu,
    "cores": os.cpu_count() or 0,
    "os": os_name,
    "kernel": f"{platform.system()} {platform.release()} {platform.machine()}",
}

existing = doc.get("results", [])
updated_keys = {(r["corpus"], r["solver"]) for r in new_rows}
merged = [r for r in existing if (r["corpus"], r["solver"]) not in updated_keys] + new_rows
doc["results"] = merged

with open(path, "w", encoding="utf-8") as f:
    json.dump(doc, f, indent=2)
    f.write("\n")
PYEOF
    echo "Updated $DATA_JSON" >&2
fi
