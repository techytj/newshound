//! The themes: their words and their missing words, from assets/themes.txt, which is built
//! into the game. Every puzzle is made from them on the spot, on the player's own device.
//! Nothing is ever fetched.
//!
//! In that file a theme starts with `@name|picture`, then come its words on one line, then
//! its missing words, each with a hint. New themes go at the end: saved games know a theme
//! by its place. The first 26 words of the first eight must stay as they are, because games
//! saved by version 0.1 depend on them.

use crate::puzzle::{Rng, LEVELS};
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Theme {
    /// As in "seven letters, to do with ...".
    pub name: &'static str,
    /// Which engraving goes with it.
    pub plate: usize,
    pub words: Vec<&'static str>,
    /// Missing words, each with its hint. None is in the list above, or in any other theme,
    /// or can be rearranged into another everyday word.
    pub secrets: Vec<(&'static str, &'static str)>,
}

pub fn themes() -> &'static [Theme] {
    static ALL: OnceLock<Vec<Theme>> = OnceLock::new();
    ALL.get_or_init(|| {
        let upper = |s: &str| -> &'static str { s.to_uppercase().leak() };
        let mut all: Vec<Theme> = vec![];
        for block in include_str!("../assets/themes.txt").split('@').skip(1) {
            let mut lines = block.lines();
            let (name, plate) = lines.next().and_then(|l| l.split_once('|')).expect("a theme's name");
            let words = upper(lines.next().unwrap()).split(' ').collect();
            let secrets = lines.filter_map(|l| l.split_once(' ')).map(|(w, hint)| (upper(w), hint)).collect();
            all.push(Theme { name, plate: plate.parse().unwrap(), words, secrets });
        }
        all
    })
}

/// When each word was last seen: the higher, the later.
fn last_seen(recent: &[String]) -> HashMap<&str, usize> {
    recent.iter().enumerate().map(|(i, w)| (w.as_str(), i + 1)).collect()
}

/// The theme for a new puzzle: one of the dozen that have rested longest, and not with
/// the picture that was on either of the last two. Those with a missing word left that
/// this player has never seen go first.
pub fn next_theme(seen: &[usize], level: usize, recent: &[String], seed: u64) -> usize {
    let all = themes();
    let mut v: Vec<usize> = (0..all.len()).collect();
    Rng::new(seed ^ 0x7E3E).shuffle(&mut v);
    v.sort_by_key(|t| seen.iter().rposition(|s| s == t).map_or(0, |i| i + 1));
    v.truncate(all.len() / 2);
    let known = last_seen(recent);
    let (fresh, rest): (Vec<usize>, Vec<usize>) = v.iter().partition(|t| all[**t].secrets.iter().any(|(w, _)| fits(w, level, 0) && !known.contains_key(w)));
    v = [fresh, rest].concat();
    v.truncate(12);
    let just = |t: &usize| seen.iter().rev().take(2).any(|s| all.get(*s).is_some_and(|s| s.plate == all[*t].plate));
    v.iter().copied().find(|t| !just(t)).unwrap_or(v[0])
}

/// Is this missing word the right length for the level, give or take?
fn fits(w: &str, level: usize, slack: usize) -> bool {
    let (least, most) = LEVELS[level].secret;
    (least - slack..=most + slack).contains(&w.len())
}

/// The words a new puzzle may use, those that have rested longest first.
pub fn word_pool(theme: usize, recent: &[String], seed: u64) -> Vec<String> {
    let mut v = themes()[theme].words.clone();
    Rng::new(seed ^ 0xB00C).shuffle(&mut v);
    let seen = last_seen(recent);
    v.sort_by_key(|w| seen.get(w).copied().unwrap_or(0));
    // the rest sit this one out, however well they would fit
    v.truncate(64);
    v.into_iter().map(String::from).collect()
}

/// The missing words a new puzzle may hide: only ones never seen before while there are
/// any, even if that takes one a letter longer or shorter than usual.
pub fn secret_pool(theme: usize, level: usize, recent: &[String], seed: u64) -> Vec<String> {
    let mut v: Vec<&str> = themes()[theme].secrets.iter().map(|s| s.0).collect();
    Rng::new(seed ^ 0x5EC7).shuffle(&mut v);
    let seen = last_seen(recent);
    for slack in 0..2 {
        let fresh: Vec<String> = v.iter().filter(|w| fits(w, level, slack) && !seen.contains_key(*w)).map(|w| w.to_string()).collect();
        if !fresh.is_empty() {
            return fresh;
        }
    }
    v.retain(|w| fits(w, level, 0));
    v.sort_by_key(|w| seen.get(w).copied());
    v.truncate(4);
    v.into_iter().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn themes_are_sound() {
        let (mut names, mut told) = (HashSet::new(), HashSet::new());
        for t in themes() {
            assert!(names.insert(t.name) && t.name.len() <= 20 && t.plate < 8, "{}", t.name);
            assert!(t.words.len() >= 74, "{}: {} words", t.name, t.words.len());
            assert_eq!(t.words.iter().collect::<HashSet<_>>().len(), t.words.len(), "{}", t.name);
            for w in &t.words {
                let back: String = w.chars().rev().collect();
                assert!((4..=12).contains(&w.len()) && w.bytes().all(|c| c.is_ascii_uppercase()) && back != *w, "{}: {w}", t.name);
            }
            for (w, hint) in &t.secrets {
                assert!(told.insert(*w), "{w} is in two themes");
                assert!((5..=10).contains(&w.len()) && w.bytes().all(|c| c.is_ascii_uppercase()) && !t.words.contains(w), "{w}");
                assert!((8..=58).contains(&hint.len()) && hint.is_ascii() && !hint.to_uppercase().contains(w), "{w}: {hint}");
            }
            for l in &LEVELS {
                let n = t.secrets.iter().filter(|s| (l.secret.0..=l.secret.1).contains(&s.0.len())).count();
                assert!(n >= 5, "{}: only {n} missing words for {}", t.name, l.name);
            }
        }
        assert!(names.len() >= 100 && told.len() >= 2500);
    }

    #[test]
    fn seen_things_rest() {
        let recent: Vec<String> = themes()[0].words[..20].iter().map(|s| s.to_string()).collect();
        let pool = word_pool(0, &recent, 5);
        assert!(pool.len() == 64 && pool.iter().all(|w| !recent.contains(w)));
        let mut seen = vec![];
        for i in 0..400 {
            let t = next_theme(&seen, 0, &[], i * 77);
            let rest = seen.iter().rev().position(|s| *s == t).unwrap_or(999);
            assert!(rest >= themes().len() / 2 - 12, "a theme came back after {rest}");
            seen.push(t);
        }
    }
}
