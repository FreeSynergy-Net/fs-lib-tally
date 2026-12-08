//! The draws of `draw.sha256.v1`, against vectors made with `sha256sum` and `bc`, not with this code.
//!
//! Redo one key: `printf '%s\x00%s' "$SEED" carol | sha256sum`.
//! Redo one pick: `{ printf '%s\x01' "$SEED"; printf '\0\0\0\0\0\0\0\0'; } | sha256sum`, the hash modulo 5.
#![cfg(feature = "draw")]

use fs_tally::Error;
use fs_tally::draw::{RULE, draws};

const SEED: &[u8] = b"FreeSynergy draw test vector 001";

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

fn draw(word: &str, seed: &[u8], candidates: &[&str], n: usize) -> Result<Vec<String>, Error> {
    draws().get(word).unwrap().draw(seed, &ids(candidates), n)
}

#[test]
fn the_rule_word_and_the_two_words() {
    assert_eq!(RULE, "draw.sha256.v1");
    assert_eq!(draws().keys().collect::<Vec<_>>(), ["chance", "lot"]);
}

#[test]
fn lots_follow_the_keys_whatever_order_the_candidates_come_in() {
    // Keys, lowest first: carol 10512a7a, bob 93f8d4cd, alice b7b0e80a, dora d375bbbd, erin dfc38013.
    let order = ids(&["carol", "bob", "alice", "dora", "erin"]);
    for given in [
        ["alice", "bob", "carol", "dora", "erin"],
        ["erin", "carol", "alice", "dora", "bob"],
    ] {
        assert_eq!(draw("lot", SEED, &given, 5).unwrap(), order);
        assert_eq!(draw("lot", SEED, &given, 2).unwrap(), order[..2]);
        assert_eq!(draw("lot", SEED, &given, 0).unwrap(), ids(&[]));
    }
}

#[test]
fn chance_puts_back_and_follows_the_counter() {
    // Hash modulo 5 for k = 0..=7: 4 2 3 4 3 0 1 3.
    let picks = ids(&[
        "erin", "carol", "dora", "erin", "dora", "alice", "bob", "dora",
    ]);
    let given = ["erin", "carol", "alice", "dora", "bob"];
    assert_eq!(draw("chance", SEED, &given, 8).unwrap(), picks);
    assert_eq!(draw("chance", SEED, &given, 1).unwrap(), picks[..1]);
    assert_eq!(
        draw("chance", SEED, &["x"], 3).unwrap(),
        ids(&["x", "x", "x"])
    );
}

#[test]
fn what_cannot_be_drawn_is_refused() {
    for word in ["lot", "chance"] {
        let invalid = |r| matches!(r, Err(Error::InvalidDraw(_)));
        assert!(invalid(draw(word, b"", &["a"], 1)), "{word}: empty seed");
        assert!(invalid(draw(word, SEED, &["a", "b", "a"], 1)), "{word}");
        assert_eq!(draw(word, SEED, &[], 1), Err(Error::NoChoices), "{word}");
    }
    assert!(matches!(
        draw("lot", SEED, &["a"], 2),
        Err(Error::InvalidDraw(_))
    ));
}
