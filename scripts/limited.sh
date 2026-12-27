#!/bin/sh
# Runs one heavy local command at a time, within a fixed share of a shared host.
# Usage: scripts/limited.sh <command> [args...]
set -eu

[ "$#" -gt 0 ] || { echo "usage: $0 <command> [args...]" >&2; exit 64; }

cpus="${LIMIT_CPUS:-2}"
memory="${LIMIT_MEMORY:-4G}"
lock="${XDG_RUNTIME_DIR:?XDG_RUNTIME_DIR is required}/board-games-heavy.lock"

export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$cpus}"

exec flock "$lock" systemd-run --user --scope --quiet \
  -p "CPUQuota=$((cpus * 100))%" -p "MemoryMax=$memory" -p MemorySwapMax=0 -p TasksMax=512 \
  nice -n 10 "$@"
