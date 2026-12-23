#!/bin/sh
# Builds everything, then times it: one program at a time, in turns, so that no framework gets
# the quiet minute of the machine. Run it on a computer that does nothing else.
#
#   ./run.sh                    all of them, three rounds
#   ROUNDS=1 ./run.sh earkeep   one of them, one round
set -e
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
all="${*:-earkeep egui gpui iced masonry slint}"
for name in $all; do
    (cd "with-$name" && cargo build --release --quiet)
done
mkdir -p results

# Waits, for up to ten minutes, until everything else together needs less than about one core.
quiet() {
    for try in $(seq 120); do
        busy=$(ps -Aeo pcpu= | tr , . | awk '{ sum += $1 } END { print int(sum) }')
        [ "$busy" -lt 130 ] && return
        [ "$try" = 1 ] && echo "waiting for the computer to be quiet ($busy% busy)" >&2
        sleep 5
    done
    echo "the computer is still busy: the results are not to be trusted" >&2
}

: > results/raw.jsonl

# The first picture needs the fonts and the program from the disk. Whoever comes first would load
# them for the others, so one run of each does not count.
quiet
for try in 0 1 2 3 4 5; do
    for name in $all; do
        if [ "$try" = 0 ]; then out=/dev/null; else out=results/raw.jsonl; fi
        ./target/release/with-"$name" first 2> "results/$name.log" >> "$out"
    done
done

for round in $(seq "${ROUNDS:-3}"); do
    for name in $all; do
        echo "round $round: $name" >&2
        quiet
        ./target/release/with-"$name" 2> "results/$name.log" >> results/raw.jsonl
    done
done
