#!/usr/bin/env bash
# The Android app for phones and tablets, into dist/, made with the SDK's own tools.
# Needs the Android SDK (build-tools, platform android-36, NDK), a JDK, cargo-ndk, and
# the Rust targets aarch64-linux-android and armv7-linux-androideabi.
#   NEWSHOUND_SIGNING  folder with release.keystore and release.pass, outside the repo
#                      (default ../newshound-android-signing). Made on the first run.
#                      Keep it safe: every later version must be signed with the same key.
#   NEWSHOUND_ABIS     default "arm64-v8a armeabi-v7a"
set -euo pipefail
cd "$(dirname "$0")/.."
# where Updates looks (src/update.rs has the usual place)
[ -f packaging/web/local.env ] && . packaging/web/local.env
export NEWSHOUND_UPDATE_URL=${NEWSHOUND_UPDATE_URL:-https://github.com/techytj/newshound/releases/latest/download/edition.json}
APP="$PWD"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
IFS=. read -r MA MI PA <<<"$V"
CODE=$((MA * 10000 + MI * 100 + PA))
SDK=${ANDROID_HOME:-$HOME/Android/Sdk}
export JAVA_HOME=${JAVA_HOME:-$HOME/Android/jdk}
export PATH="$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH"
BT="$SDK/build-tools/$(ls "$SDK/build-tools" | sort -V | tail -1)"
JAR="$SDK/platforms/android-36/android.jar"
export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-$SDK/ndk/$(ls "$SDK/ndk" | sort -V | tail -1)}
SIGN=${NEWSHOUND_SIGNING:-$APP/../newshound-android-signing}
MQ=$(ls -d "$HOME"/.cargo/registry/src/*/miniquad-$(sed -n '/^name = "miniquad"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock) | head -1)
W="$APP/target/apk"
rm -rf "$W" && mkdir -p "$W"/{crate,java,classes,dex,res,apk} dist

# 1. the game as a shared library (the same source, built as a cdylib)
{
  sed 's/^\[package\]$/[package]\nautobins = false/; /^\[build-dependencies\]/,/^$/d' Cargo.toml
  printf '\n[lib]\nname = "newshound"\npath = "%s/src/main.rs"\ncrate-type = ["cdylib"]\n' "$APP"
} > "$W/crate/Cargo.toml"
cp Cargo.lock "$W/crate/"
T=(); for a in ${NEWSHOUND_ABIS:-arm64-v8a armeabi-v7a}; do T+=(-t "$a"); done
# (the names of folders on this computer are left out of it)
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
(cd "$W/crate" && CARGO_TARGET_DIR="$APP/target/android" cargo ndk "${T[@]}" -P 24 -o "$W/apk/lib" build --release --offline)
find "$W/apk/lib" -name '*.so' ! -name 'libnewshound.so' -delete

# 2. Java: miniquad's activity, told about the screen and the Back button
sed -e "s/TARGET_PACKAGE_NAME/io.github.techytj.newshound/" -e 's/LIBRARY_NAME/newshound/' \
    -e "/\/\/% MAIN_ACTIVITY_BODY/r packaging/android/activity-body.java" \
    -e '/\/\/% MAIN_ACTIVITY_ON_CREATE/a\        rust.newshound.Screen.density(getResources().getDisplayMetrics().density);' \
    "$MQ/java/MainActivity.java" > "$W/java/MainActivity.java"
cp "$MQ/java/QuadNative.java" packaging/android/Screen.java "$W/java/"
javac -nowarn -Xlint:-options --release 11 -classpath "$JAR" -d "$W/classes" "$W"/java/*.java
"$BT/d8" --release --min-api 24 --lib "$JAR" --output "$W/dex" $(find "$W/classes" -name '*.class')

# 3. icons: a full-bleed one for launchers that cut their own shape, a rounded one for old ones
python3 - packaging/icons "$W/res" <<'PY'
import sys, os
from PIL import Image
src, res = sys.argv[1:]
full, tile = Image.open(f"{src}/full-1024.png").convert("RGB"), Image.open(f"{src}/512.png").convert("RGBA")
for d, k in [("mdpi", 1), ("hdpi", 1.5), ("xhdpi", 2), ("xxhdpi", 3), ("xxxhdpi", 4)]:
    os.makedirs(f"{res}/mipmap-{d}", exist_ok=True)
    tile.resize((int(48 * k),) * 2, Image.LANCZOS).save(f"{res}/mipmap-{d}/ic_launcher.png")
    # the launcher shows the middle 72 of 108: keep the red ring inside it
    full.resize((int(108 * k),) * 2, Image.LANCZOS).save(f"{res}/mipmap-{d}/ic_fore.png")
os.makedirs(f"{res}/mipmap-anydpi-v26", exist_ok=True)
open(f"{res}/mipmap-anydpi-v26/ic_launcher.xml", "w").write('''<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_fore" />
    <foreground android:drawable="@android:color/transparent" />
</adaptive-icon>
''')
PY

# 4. pack, align and sign
sed -e "s/VERSION_CODE/$CODE/" -e "s/VERSION_NAME/$V/" packaging/android/AndroidManifest.xml > "$W/AndroidManifest.xml"
"$BT/aapt2" compile --dir "$W/res" -o "$W/res.zip"
"$BT/aapt2" link -o "$W/base.apk" -I "$JAR" --manifest "$W/AndroidManifest.xml" "$W/res.zip"
cp "$W/dex/classes.dex" "$W/apk/"
(cd "$W/apk" && zip -q -r "$W/base.apk" classes.dex lib)
"$BT/zipalign" -f -p 4 "$W/base.apk" "$W/aligned.apk"
if [ ! -f "$SIGN/release.keystore" ]; then
  mkdir -p "$SIGN" && chmod 700 "$SIGN"
  # a password without look-alike characters (no O/0, I/l/1, S/5, Z/2, B/8, G/6)
  PASS=$(python3 -c "import secrets; print(''.join(secrets.choice('ACDEFHJKLMNPQRTUVWXYacdefhjkmnpqrtuvwxy3479') for _ in range(24)))")
  printf '%s\n' "$PASS" > "$SIGN/release.pass" && chmod 600 "$SIGN/release.pass"
  keytool -genkeypair -keystore "$SIGN/release.keystore" -alias newshound -keyalg RSA -keysize 4096 \
    -validity 36500 -storepass "$PASS" -keypass "$PASS" -dname "CN=Newshound, O=TechyTJ" >/dev/null
  echo "NEW SIGNING KEY: $SIGN/release.keystore (password in $SIGN/release.pass: $PASS)"
  echo "Back these up: every later version must be signed with the same key."
fi
OUT="dist/Nanas-Puzzle-Search-$V-android.apk"
"$BT/apksigner" sign --ks "$SIGN/release.keystore" --ks-key-alias newshound --ks-pass "file:$SIGN/release.pass" --out "$OUT" "$W/aligned.apk"
rm -f "$OUT.idsig"
"$BT/apksigner" verify "$OUT"
ls -l "$OUT"
