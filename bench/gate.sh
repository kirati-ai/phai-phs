#!/bin/sh
# The speed gate (docs/bench.md): is this tree more than 5 % slower than BASE?
#
#   sh bench/gate.sh [BASE] [user@host]
#
# BASE is a commit, a tag or a branch (HEAD by default: the work not yet committed against the last
# commit; give the last release's tag before a release). Both are built for Linux (musl, release):
# BASE from a worktree of its own in a temporary folder, this tree as it is. They run side by side
# on a Linux machine, the host named (or PHS_GATE_HOST; over ssh, a key from PHS_GATE_KEY), or this
# machine when it is Linux and none is named, and `phs gate` measures them in turns there.
# Exit 0: passed. 1: slower than allowed, a request failed, or the gate could not run.
#
# The site measured is bench/phs-mem (/products: 100 rows of escaped text, numbers and baht).
# Nothing is left behind: the worktree, the copies on the host and the sites it started are
# removed however it ends. Settings: PHS_GATE_PATHS ("/products"), PHS_GATE_ROUNDS (5),
# PHS_GATE_SECONDS (4), PHS_GATE_SLOWER (5).

set -eu

BASE=${1:-HEAD}
HOST=${2:-${PHS_GATE_HOST:-}}
PATHS=${PHS_GATE_PATHS:-/products}
ROUNDS=${PHS_GATE_ROUNDS:-5}
SECONDS_EACH=${PHS_GATE_SECONDS:-4}
SLOWER=${PHS_GATE_SLOWER:-5}
TARGET=x86_64-unknown-linux-musl

REPO=$(git rev-parse --show-toplevel)
BASE_ID=$(git -C "$REPO" rev-parse --short "$BASE^{commit}") || { echo "phs gate: no such commit: $BASE" >&2; exit 1; }
WORK=$(mktemp -d)
REMOTE=""
# bench/phs-mem is built again below (its BUILD stamp rewritten): put back as it was, only if it
# had no changes of anyone's before
BENCH_CLEAN=$(git -C "$REPO" status --porcelain -- bench/phs-mem)

cleanup() {
    if [ -n "$REMOTE" ] && [ -n "$HOST" ]; then
        ssh $SSH_OPTS "$HOST" "rm -rf '$REMOTE'" >/dev/null 2>&1 || true
    fi
    if [ -d "$WORK/base" ]; then
        git -C "$REPO" worktree remove --force "$WORK/base" >/dev/null 2>&1 || true
    fi
    rm -rf "$WORK"
    if [ -z "$BENCH_CLEAN" ]; then
        git -C "$REPO" checkout -- bench/phs-mem >/dev/null 2>&1 || true
    fi
}
SSH_OPTS="-o BatchMode=yes -o ConnectTimeout=20"
if [ -n "${PHS_GATE_KEY:-}" ]; then
    SSH_OPTS="$SSH_OPTS -i $PHS_GATE_KEY"
fi
trap cleanup EXIT INT TERM

say() { echo "phs gate: $*"; }

# BEFORE: BASE as it was committed (its pages as its own phs wrote them), LF as in the repository
say "BEFORE = $BASE ($BASE_ID)"
git -C "$REPO" -c core.autocrlf=false worktree add --detach "$WORK/base" "$BASE_ID" >/dev/null 2>&1
(cd "$WORK/base/bench/phs-mem" && cargo build --offline --release --target $TARGET --quiet)
cp "$WORK/base/bench/phs-mem/target/$TARGET/release/bench-phs-mem" "$WORK/before"

# AFTER: this tree, its pages written again by this tree's phs (so a change of the compiler counts)
say "AFTER = this tree ($(git -C "$REPO" rev-parse --short HEAD)$(git -C "$REPO" diff --quiet HEAD -- crates apps bench || echo ' + changes'))"
(cd "$REPO" && cargo build --offline -p phs-cli --quiet)
PHS_HERE="$REPO/target/debug/phs"
[ -x "$PHS_HERE" ] || PHS_HERE="$REPO/target/debug/phs.exe"
"$PHS_HERE" build "$REPO/bench/phs-mem" >/dev/null
(cd "$REPO/bench/phs-mem" && cargo build --offline --release --target $TARGET --quiet)
cp "$REPO/bench/phs-mem/target/$TARGET/release/bench-phs-mem" "$WORK/after"

# the gate itself, for the machine that runs it
(cd "$REPO" && cargo build --offline --release -p phs-cli --target $TARGET --quiet)
cp "$REPO/target/$TARGET/release/phs" "$WORK/phs"
cp -r "$REPO/bench/phs-mem/public" "$WORK/public"

set -- "--rounds" "$ROUNDS" "--seconds" "$SECONDS_EACH" "--slower" "$SLOWER"
for p in $PATHS; do
    set -- "$@" "--path" "$p"
done

if [ -n "$HOST" ]; then
    REMOTE="/tmp/phs-gate-$$-$(date +%s)"
    say "on $HOST"
    ssh $SSH_OPTS "$HOST" "mkdir -p '$REMOTE'"
    scp -q $SSH_OPTS -r "$WORK/before" "$WORK/after" "$WORK/phs" "$WORK/public" "$HOST:$REMOTE/"
    ssh $SSH_OPTS "$HOST" "cd '$REMOTE' && chmod +x before after phs && ./phs gate ./before ./after --root . $*"
else
    [ "$(uname -s)" = Linux ] || { echo "phs gate: give a Linux host (user@host or PHS_GATE_HOST): the builds are for Linux" >&2; exit 1; }
    chmod +x "$WORK/before" "$WORK/after" "$WORK/phs"
    (cd "$WORK" && ./phs gate ./before ./after --root . "$@")
fi
