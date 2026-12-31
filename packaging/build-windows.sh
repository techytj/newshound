#!/usr/bin/env bash
# The Windows 10/11 installer and a portable zip, into dist/, cross-built in a Fedora
# container. Needs podman, and rustup with the x86_64-pc-windows-gnu target.
set -euo pipefail
cd "$(dirname "$0")/.."
# where Updates looks (src/update.rs has the usual place)
[ -f packaging/web/local.env ] && . packaging/web/local.env
export NEWSHOUND_UPDATE_URL=${NEWSHOUND_UPDATE_URL:-https://github.com/techytj/newshound/releases/latest/download/edition.json}
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p dist
if ! podman image exists localhost/newshound-windows; then
  podman build -t localhost/newshound-windows - <<'C'
FROM registry.fedoraproject.org/fedora:latest
RUN dnf install -y mingw64-gcc mingw32-nsis gcc && dnf clean all
C
fi
# Mesa's software OpenGL, for PCs without a 3D driver
GL=target/softgl
if [ ! -f $GL/opengl32.dll ]; then
  mkdir -p $GL/x
  curl -sSfL -o $GL/x/mesa.7z https://github.com/pal1000/mesa-dist-win/releases/download/26.3.1/mesa3d-26.3.1-release-msvc.7z
  python3 -c "import shutil,sys; sys.exit(0 if shutil.which('7z') else 'needs 7z')"
  7z x $GL/x/mesa.7z -o$GL/x x64/opengl32.dll x64/libgallium_wgl.dll >/dev/null
  mv $GL/x/x64/*.dll $GL/ && rm -r $GL/x
fi
RUST="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu"
podman run --rm --security-opt label=disable -v "$PWD:/w" -v "$RUST:/rust:ro" -v "$HOME/.cargo/registry:/cargo/registry" \
  -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/w/target/windows -e V="$V" -e NEWSHOUND_UPDATE_URL -w /w localhost/newshound-windows bash -euo pipefail -c '
  PATH=/rust/bin:$PATH CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    cargo build --release --locked --offline --target x86_64-pc-windows-gnu
  makensis -V2 -DVERSION=$V -DBIN=/w/target/windows/x86_64-pc-windows-gnu/release/newshound.exe -DSOFTGL=/w/target/softgl \
    -DOUT=/w/dist/Nanas-Puzzle-Search-$V-windows-setup.exe packaging/windows/installer.nsi'
python3 - "$V" <<'PY'
import sys, zipfile, glob, os
v = sys.argv[1]
exe = "target/windows/x86_64-pc-windows-gnu/release/newshound.exe"
with zipfile.ZipFile(f"dist/Nanas-Puzzle-Search-{v}-windows-portable.zip", "w", zipfile.ZIP_DEFLATED) as z:
    z.write(exe, "Nanas Puzzle Search/newshound.exe")
    z.write(exe, "Nanas Puzzle Search/softgl/newshound.exe")
    for f in glob.glob("target/softgl/*.dll"): z.write(f, "Nanas Puzzle Search/softgl/" + os.path.basename(f))
    for f in glob.glob("assets/OFL-*.txt"): z.write(f, "Nanas Puzzle Search/fonts/" + os.path.basename(f))
PY
ls -l dist | grep -i windows
