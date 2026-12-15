#!/usr/bin/env bash
set -euo pipefail

# Usage: ./bench.sh [number-of-runs]
RUNS="${1:-10}"

if ! [[ "$RUNS" =~ ^[0-9]+$ ]] || (( RUNS < 1 )); then
    echo "Usage: $0 <number-of-runs>" >&2
    exit 1
fi

echo "Building release binary (once)..."
cargo build --release --quiet

BIN="./target/release/Container-Loading"
echo "Running $RUNS run(s) of $BIN"
echo

total=0
for ((i = 1; i <= RUNS; i++)); do
    elapsed=$( "$BIN" 2>&1 | sed -n 's/^Elapsed: //p' )
    if [[ -z "$elapsed" ]]; then
        echo "Failed to read elapsed time on run $i" >&2
        exit 1
    fi
    printf 'Run %2d: %s s\n' "$i" "$elapsed"
    total=$(awk -v a="$total" -v b="$elapsed" 'BEGIN { printf "%.6f", a + b }')
done

avg=$(awk -v t="$total" -v n="$RUNS" 'BEGIN { printf "%.4f", t / n }')
echo
echo "Average elapsed time over $RUNS runs: $avg s"
