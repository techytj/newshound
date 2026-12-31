# Nana's Puzzle Search

A word search printed like an old newspaper, for Windows, Linux, Android, iPad, iPhone and the web.

**Play it now at [techytj.cc/nana](https://techytj.cc/nana)**, or get it for your computer or Android from [Releases](https://github.com/techytj/newshound/releases/latest).

![A puzzle](docs/page.png)

Every puzzle is a page of an old newspaper, with big letters and a big list of wanted words, easy on older eyes. The game makes each one itself, on your device, so it never runs out and never needs the internet. You circle the words with a red pencil and they get crossed off the list.

That isn't the end of it. The letters nobody circled spell one more word, to do with the puzzle's theme. Pick them up, put them in order, and Nana makes a proper fuss of you.

![Putting the missing word together](docs/missing.png)

![The missing word, found](docs/party.png)

## Playing

Drag from the first letter of a word to the last, or click the first letter and then the last. Right-click or Esc cancels. On a touch screen, the letters you've covered are spelled out large at the top of the page, clear of your hand.

| Daily puzzle | Grid | Words | Missing word |
|---|---|---|---|
| Morning | 8 x 8 | 8 to 13 | 5 to 7 letters |
| Evening | 10 x 10 | 12 to 19 | 7 to 9 letters |
| Big | 12 x 12 | 16 to 26 | 8 to 10 letters |

In every puzzle, words can run across, down or along a diagonal, forwards or backwards. There are 124 themes, about 5,500 different words and 2,700 missing words, each with its own riddle. The game remembers what it has shown you: a missing word only comes back once you have seen the others, and a theme or a word rests as long as it can.

The themes are in `assets/themes.txt`; `cargo test --release -- --ignored --nocapture` plays eighteen months and counts what comes round again.

Can't find a word? Press Hint, then tap that word in the list: a blue ring shows where its first letter is.

![A hint](docs/hint.png)

When the list is done, every letter that belongs to a word is shaded. Tap each letter that isn't in a word (or sweep over several). Then a box opens: tap the letters in order, drag them about, or type. Stuck there? The first hint is a riddle, and each one after that puts a letter in its place.

There is one of each a day. Solve it and it gets a tick, and says "Complete for Today" until midnight. The Evening puzzle opens at 6 PM and closes at midnight, by the clock on your device; one you haven't finished waits for the next evening. **New Puzzle** is for when that isn't enough: a random puzzle of any size, as many as you like.

Each keeps its own game in progress. Keys: `1` `2` `3` are the daily puzzles, `C` gives a hint, `N` is a new puzzle, `M` turns sound on or off, `F11` is full screen.

The game was called Newshound before version 0.4. The program, its packages and its folders still are, so a new version goes in over the old one and finds your games.

Saves are in `~/.local/share/newshound` on Linux and `%APPDATA%\newshound` on Windows. The web version keeps them in the browser.

## Updates

The game never looks for updates by itself. Press **Updates** (or U), then **Check for updates**. An installed game opens the download page if there is something newer. The web version downloads the new copy, checks every file, and only then switches to it. If the new one won't start, the old one comes back.

The web version keeps its whole self on your device from the first visit. If the website goes down or disappears, it carries on. Deleting the app or clearing the browser's data does remove it.

## Installing

| System | File | How |
|---|---|---|
| Windows 10/11 | `Nanas-Puzzle-Search-*-windows-setup.exe` | Run it. It isn't code-signed, so SmartScreen may ask: More info, then Run anyway. There's a portable zip too. |
| Fedora | `newshound-*.x86_64.rpm` | `sudo dnf install ./newshound-*.rpm` |
| Debian 12+, Ubuntu 22.04+ | `newshound_*_amd64.deb` | `sudo apt install ./newshound_*.deb` |
| Arch | `newshound-*.pkg.tar.zst` | `sudo pacman -U newshound-*.pkg.tar.zst` |
| Android 7+ | `Nanas-Puzzle-Search-*-android.apk` | Open it on the phone or tablet and allow the install |
| iPad, iPhone | [the web version](https://techytj.cc/nana) | Open it in Safari, then Share, Add to Home Screen. After that it works offline. |

## Building

You need Rust, then `cargo run --release`. You don't need the ALSA dev package on Linux: `build.rs` links against the normal ALSA library if the dev one is missing.

`cargo test --release` checks the puzzles, the word lists, the page layouts and old saved games.

`packaging/build-all.sh` builds every package into `dist/`. Each script in `packaging/` says what it needs. The web version ends up in `target/web/`. Any web server can host it, but it has to be https for the offline part to work. `node packaging/web/test.mjs` plays it in a browser while its website goes down, vanishes or sends bad updates.

Installed games ask for `edition.json` on the latest GitHub release. Set `NEWSHOUND_UPDATE_URL` when building to use your own server; `packaging/web/deploy.sh` puts the web version, that file and a download page there.

## How it's made

It's written in Rust with [macroquad](https://macroquad.rs). There are no image or sound files: the engravings, paper, desk, pencil and sounds are all made in code.

The typefaces are UnifrakturCook, Abril Fatface and Old Standard, all under the SIL Open Font License. Their licences are in `assets/`.
