#!/usr/bin/env bash
# Draw the app icon with the game itself and cut every size from it. The results are
# kept in the repo, so this is only needed after changing the icon.
set -euo pipefail
cd "$(dirname "$0")/icons"
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
gamescope --backend headless -W 1024 -H 1024 -- env -u WAYLAND_DISPLAY ../../target/release/newshound --icon "$W/full.png" >/dev/null 2>&1
python3 - "$W/full.png" <<'PY'
import sys
from PIL import Image, ImageDraw
im = Image.open(sys.argv[1]).convert("RGBA")
# (written bottom row first, and the paper's rough edge is trimmed off)
a = im.getpixel((im.width // 2, 40))
im = im.crop((22, 22, im.width - 22, im.height - 22)).resize((1024, 1024), Image.LANCZOS)
im.putalpha(255)
im.convert("RGB").save("full-1024.png")          # iPad, Android: they round the corners themselves
m = Image.new("L", (4096, 4096)); ImageDraw.Draw(m).rounded_rectangle((60, 60, 4035, 4035), 860, fill=255)
r = im.copy(); r.putalpha(m.resize((1024, 1024), Image.LANCZOS))
for s in (16, 32, 48, 64, 128, 256, 512):
    r.resize((s, s), Image.LANCZOS).save(f"{s}.png")
r.save("newshound.ico", sizes=[(s, s) for s in (16, 32, 48, 64, 128, 256)])
PY
ls
