#!/usr/bin/env bash
# Every platform at once, into dist/ (see the individual scripts for what each needs).
set -euo pipefail
cd "$(dirname "$0")/.."
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo fetch --locked
L=target/logs; mkdir -p $L
declare -A P
for t in linux windows android web; do packaging/build-$t.sh > $L/$t.log 2>&1 & P[$t]=$!; done
bad=0
for t in "${!P[@]}"; do if wait "${P[$t]}"; then echo "$t: done"; else echo "$t: FAILED"; tail -15 $L/$t.log; bad=1; fi; done
grep -h -A1 "NEW SIGNING KEY" $L/android.log || true
[ $bad = 0 ] || exit 1
(cd dist && sha256sum *"$V"* > SHA256SUMS-"$V".txt)
ls -lh dist | grep "$V"
