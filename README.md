# Newshound

A word search printed like an old newspaper, for Windows, Linux, Android, iPad, iPhone and the web.

![The front page](docs/page.png)

Every puzzle is the front page of The Newshound, with a daft story, an engraving and a list of wanted words. The game writes each one itself, on your device, so it never runs out and never needs the internet. You circle the words with a red pencil and they get crossed off the list. Find them all and a special edition spins in.

![The special edition](docs/extra.png)

## Playing

Drag from the first letter of a word to the last, or click the first letter and then the last. Right-click or Esc cancels. On a touch screen, a slip of paper above your finger spells out the letters you've covered.

| Edition | Grid | Words | Directions |
|---|---|---|---|
| Morning | 10 x 10 | 8 | across and down |
| Evening | 13 x 13 | 12 | adds diagonals |
| Sunday | 16 x 16 | 16 | all eight, including backwards |

Each edition keeps its own game in progress. Keys: `1` `2` `3` switch edition, `C` gives a clue, `N` prints a new edition, `M` turns sound on or off, `F11` is full screen.

Saves are in `~/.local/share/newshound` on Linux and `%APPDATA%\newshound` on Windows. The web version keeps them in the browser.

## Updates

The game never looks for updates by itself. Press **Updates** (or U), then **Check for updates**. An installed game opens the download page if there is something newer. The web version downloads the new copy, checks every file, and only then switches to it. If the new one won't start, the old one comes back.

The web version keeps its whole self on your device from the first visit. If the website goes down or disappears, it carries on. Deleting the app or clearing the browser's data does remove it.

## Installing

| System | File | How |
|---|---|---|
| Windows 10/11 | `Newshound-*-windows-setup.exe` | Run it. It isn't code-signed, so SmartScreen may ask: More info, then Run anyway. There's a portable zip too. |
| Fedora | `newshound-*.x86_64.rpm` | `sudo dnf install ./newshound-*.rpm` |
| Debian 12+, Ubuntu 22.04+ | `newshound_*_amd64.deb` | `sudo apt install ./newshound_*.deb` |
| Arch | `newshound-*.pkg.tar.zst` | `sudo pacman -U newshound-*.pkg.tar.zst` |
| Android 7+ | `Newshound-*-android.apk` | Open it on the phone or tablet and allow the install |
| iPad, iPhone | the web version | Open it in Safari, then Share, Add to Home Screen. After that it works offline. |

## Building

You need Rust, then `cargo run --release`. You don't need the ALSA dev package on Linux: `build.rs` links against the normal ALSA library if the dev one is missing.

`cargo test --release` checks the puzzles, the stories, the page layouts and old saved games.

`packaging/build-all.sh` builds every package into `dist/`. Each script in `packaging/` says what it needs. The web version ends up in `target/web/`. Any web server can host it, but it has to be https for the offline part to work. `node packaging/web/test.mjs` plays it in a browser while its website goes down, vanishes or sends bad updates.

Installed games ask for `edition.json` on the latest GitHub release. Set `NEWSHOUND_UPDATE_URL` when building to use your own server; `packaging/web/deploy.sh` puts the web version, that file and a download page there.

## How it's made

It's written in Rust with [macroquad](https://macroquad.rs). There are no image or sound files: the engravings, paper, desk, pencil and sounds are all made in code.

The typefaces are UnifrakturCook, Abril Fatface and Old Standard, all under the SIL Open Font License. Their licences are in `assets/`.
