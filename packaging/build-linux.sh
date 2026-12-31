#!/usr/bin/env bash
# Fedora, Debian/Ubuntu and Arch packages plus a plain tarball, into dist/.
# Built against Ubuntu 22.04's C library, so one build runs on all of them.
# Needs podman, and Rust from rustup.
set -euo pipefail
cd "$(dirname "$0")/.."
# where Updates looks (src/update.rs has the usual place)
[ -f packaging/web/local.env ] && . packaging/web/local.env
export NEWSHOUND_UPDATE_URL=${NEWSHOUND_UPDATE_URL:-https://github.com/techytj/newshound/releases/latest/download/edition.json}
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p dist
if ! podman image exists localhost/newshound-linux; then
  podman build -t localhost/newshound-linux - <<'C'
FROM docker.io/library/ubuntu:22.04
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends gcc libc6-dev libasound2-dev rpm dpkg-dev curl ca-certificates file && rm -rf /var/lib/apt/lists/*
C
fi
RUST="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu"
podman run --rm --security-opt label=disable -v "$PWD:/w" -v "$RUST:/rust:ro" -v "$HOME/.cargo/registry:/cargo/registry" \
  -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/w/target/linux -e V="$V" -e NEWSHOUND_UPDATE_URL -w /w localhost/newshound-linux bash -euo pipefail -c '
  PATH=/rust/bin:$PATH cargo build --release --locked --offline
  S=/tmp/stage
  install -Dm755 target/linux/release/newshound $S/usr/bin/newshound
  install -Dm644 packaging/linux/newshound.desktop $S/usr/share/applications/newshound.desktop
  for s in 16 32 48 64 128 256 512; do install -Dm644 packaging/icons/$s.png $S/usr/share/icons/hicolor/${s}x$s/apps/newshound.png; done
  for f in assets/OFL-*.txt; do install -Dm644 $f $S/usr/share/doc/newshound/$(basename $f); done
  tar -C $S --owner=0 --group=0 -czf dist/newshound-$V-linux-x86_64.tar.gz usr
  # Debian, Ubuntu
  D=/tmp/deb; cp -a $S $D; mkdir $D/DEBIAN
  cat > $D/DEBIAN/control <<C
Package: newshound
Version: $V
Section: games
Priority: optional
Architecture: amd64
Installed-Size: $(du -sk $S | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libasound2t64 | libasound2, libgl1, libx11-6, libxi6, libxkbcommon0
Maintainer: techytj <31286782+techytj@users.noreply.github.com>
Homepage: https://github.com/techytj/newshound
Description: Nana'\''s Puzzle Search, a word search printed like an old newspaper
 Big letters, a big word list, and a new puzzle whenever you like, made on
 your own computer. Circle the hidden words with a red pencil.
C
  dpkg-deb --root-owner-group -Zxz --build $D dist/newshound_${V}_amd64.deb
  # Fedora
  rpmbuild -bb packaging/rpm/newshound.spec --define "_topdir /tmp/rpm" --define "ver $V" --define "stage $S" >/dev/null
  cp /tmp/rpm/RPMS/x86_64/*.rpm dist/'
# Arch: packed by makepkg itself, which will not run as root
podman run --rm --security-opt label=disable -v "$PWD:/w" -e V="$V" docker.io/library/archlinux:base-devel bash -euo pipefail -c '
  useradd -m b; mkdir /home/b/p; cd /home/b/p
  sed "s/@VERSION@/$V/" /w/packaging/arch/PKGBUILD > PKGBUILD
  cp /w/dist/newshound-$V-linux-x86_64.tar.gz .; chown -R b .
  su b -c "PKGEXT=.pkg.tar.zst makepkg --nodeps --noconfirm" >/dev/null 2>&1
  cp *.pkg.tar.zst /w/dist/'
ls -l dist | grep "$V"
