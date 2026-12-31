#!/usr/bin/env bash
# The web app into target/web/ (any plain web server can host it) and a zip in dist/.
# Needs rustup with the wasm32-unknown-unknown target. To install on a phone or an iPad
# and play offline it must be served over https.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
MQ=$(ls -d "$HOME"/.cargo/registry/src/*/macroquad-$(sed -n '/^name = "macroquad"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock) | head -1)
# (this copy may go on a public site: leave the names of folders on this computer out of it.
# RUSTFLAGS takes the place of the flags in .cargo/config.toml, so those are repeated here)
export RUSTFLAGS="-C link-arg=--allow-undefined -C target-feature=+simd128 --remap-path-prefix=$HOME=/build"
CARGO_TARGET_DIR=target/wasm cargo build --release --locked --target wasm32-unknown-unknown
O=target/web; rm -rf $O; mkdir -p $O dist
cp target/wasm/wasm32-unknown-unknown/release/newshound.wasm "$MQ/js/mq_js_bundle.js" packaging/web/{index.html,newshound.js,sw.js,manifest.webmanifest} assets/OFL-*.txt $O/
python3 - "$O" <<'PY'
import sys, os
from PIL import Image
o = sys.argv[1]; ic = "packaging/icons"
tile, full = Image.open(f"{ic}/512.png"), Image.open(f"{ic}/full-1024.png")
for s in (64, 192, 512): tile.resize((s, s), Image.LANCZOS).save(f"{o}/icon-{s}.png")
full.resize((180, 180), Image.LANCZOS).save(f"{o}/icon-180.png")
full.resize((512, 512), Image.LANCZOS).save(f"{o}/icon-full-512.png")
def fill(f, **kw):
    s = open(f"{o}/{f}").read()
    for k, v in kw.items(): s = s.replace(f"@{k}@", v)
    open(f"{o}/{f}", "w").write(s)
fill("newshound.js", WASM_BYTES=str(os.path.getsize(f"{o}/newshound.wasm")))
PY
python3 packaging/web/edition.py $O "$V"
Z="$PWD/dist/Nanas-Puzzle-Search-$V-web.zip"; rm -f "$Z"; (cd $O && zip -q -r "$Z" .)
ls -l $O "$Z"
