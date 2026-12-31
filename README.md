# Newshound

A word search printed like an old newspaper, for Linux.

![The front page](docs/page.png)

Every puzzle is the front page of The Newshound, with a daft story, an engraving and a list of wanted words. You circle the words with a red pencil and they get crossed off the list. Find them all and a special edition spins in.

![The special edition](docs/extra.png)

## Playing

Drag from the first letter of a word to the last, or click the first letter and then the last. Right-click or Esc cancels.

| Edition | Grid | Words | Directions |
|---|---|---|---|
| Morning | 10 x 10 | 8 | across and down |
| Evening | 13 x 13 | 12 | adds diagonals |
| Sunday | 16 x 16 | 16 | all eight, including backwards |

Each edition keeps its own game in progress. Keys: `1` `2` `3` switch edition, `C` gives a clue, `N` prints a new edition, `M` turns sound on or off, `F11` is full screen.

Saves are in `~/.local/share/newshound`.

## Building

You need Rust, then:

```
cargo run --release
```

You don't need the ALSA dev package: `build.rs` links against the normal ALSA library if the dev one is missing.

`cargo test --release` checks the puzzles and the page layouts.

## How it's made

It's written in Rust with [macroquad](https://macroquad.rs). There are no image or sound files: the engravings, paper, desk, pencil and sounds are all made in code.

The typefaces are UnifrakturCook, Abril Fatface and Old Standard, all under the SIL Open Font License. Their licences are in `assets/`.
