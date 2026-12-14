//! The lot orders of `lot.sha256.v1`, against vectors made with `sha256sum` and `bc`, not with this code.
//!
//! Redo one key: `printf '%s\x00%s' "$SEED" carol | sha256sum`.
//! Redo one pick: `{ printf '%s\x01' "$SEED"; printf '\0\0\0\0\0\0\0\0'; } | sha256sum`, the hash modulo 5.
#![cfg(feature = "lots")]

use fs_lib_tally::lots::{RULE, lot_orders};
use fs_lib_tally::{Arguments, Ballot, Error, evaluate, methods};

const SEED: &[u8] = b"FreeSynergy draw test vector 001";

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

fn pick(word: &str, seed: &[u8], candidates: &[&str], n: usize) -> Result<Vec<String>, Error> {
    lot_orders()
        .get(word)
        .unwrap()
        .order(seed, &ids(candidates), n)
}

#[test]
fn the_rule_word_and_the_two_words() {
    // The word that goes into records: pinned.
    assert_eq!(RULE, "lot.sha256.v1");
    assert_eq!(lot_orders().keys().collect::<Vec<_>>(), ["chance", "lot"]);
}

#[test]
fn lots_follow_the_keys_whatever_order_the_candidates_come_in() {
    // Keys, lowest first: carol 10512a7a, bob 93f8d4cd, alice b7b0e80a, dora d375bbbd, erin dfc38013.
    let order = ids(&["carol", "bob", "alice", "dora", "erin"]);
    for given in [
        ["alice", "bob", "carol", "dora", "erin"],
        ["erin", "carol", "alice", "dora", "bob"],
    ] {
        assert_eq!(pick("lot", SEED, &given, 5).unwrap(), order);
        assert_eq!(pick("lot", SEED, &given, 2).unwrap(), order[..2]);
        assert_eq!(pick("lot", SEED, &given, 0).unwrap(), ids(&[]));
    }
}

#[test]
fn chance_puts_back_and_follows_the_counter() {
    // Hash modulo 5 for k = 0..=7: 4 2 3 4 3 0 1 3.
    let picks = ids(&[
        "erin", "carol", "dora", "erin", "dora", "alice", "bob", "dora",
    ]);
    let given = ["erin", "carol", "alice", "dora", "bob"];
    assert_eq!(pick("chance", SEED, &given, 8).unwrap(), picks);
    assert_eq!(pick("chance", SEED, &given, 1).unwrap(), picks[..1]);
    assert_eq!(
        pick("chance", SEED, &["x"], 3).unwrap(),
        ids(&["x", "x", "x"])
    );
}

#[test]
fn what_cannot_be_ordered_is_refused() {
    for word in ["lot", "chance"] {
        let invalid = |r| matches!(r, Err(Error::InvalidLot(_)));
        assert!(invalid(pick(word, b"", &["a"], 1)), "{word}: empty seed");
        assert!(invalid(pick(word, SEED, &["a", "b", "a"], 1)), "{word}");
        assert_eq!(pick(word, SEED, &[], 1), Err(Error::NoChoices), "{word}");
    }
    assert!(matches!(
        pick("lot", SEED, &["a"], 2),
        Err(Error::InvalidLot(_))
    ));
}

/// Two places, a = 3, b = 2, c = 2: the lot is for the one place left, between b and c only.
#[test]
fn a_tied_result_is_ordered_at_the_cut_only() {
    let all = Ballot::Multiple(ids(&["a", "b", "c"]));
    let ballots = [all.clone(), all, Ballot::Multiple(ids(&["a"]))];
    let two = Arguments::new().with("places", 2);
    let methods = methods();
    let approval = methods.get("approval").unwrap();
    let tally = evaluate(approval, &two, &ids(&["a", "b", "c"]), &ballots).unwrap();
    let tie = tally.tie.unwrap();
    assert_eq!((&tie.choices, tie.places), (&ids(&["b", "c"]), 1));
    let lots = lot_orders();
    let ordered = lots
        .get("lot")
        .unwrap()
        .order(SEED, &tie.choices, tie.places);
    assert_eq!(ordered.unwrap().len(), 1);
}
