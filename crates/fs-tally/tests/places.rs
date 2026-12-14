//! The argument `places`: a tie is more choices at the cut line than places asked.
mod common;
use common::*;
use fs_lib_tally::{Arguments, Ballot, Error, methods};

fn places(word: &'static str, n: i64) -> Method {
    Method {
        word,
        arguments: Arguments::new().with("places", n),
    }
}

/// `n` approval ballots for each entry.
fn approvals(spec: &[(&[&str], usize)]) -> Vec<Ballot> {
    spec.iter()
        .flat_map(|&(v, n)| (0..n).map(move |_| multi(v)))
        .collect()
}

#[test]
fn one_place_and_an_equal_top_is_a_tie_also_above_half() {
    // 10 ballots, a = 6, b = 6.
    let ballots = approvals(&[(&["a", "b"], 2), (&["a"], 4), (&["b"], 4)]);
    for m in [method("approval"), places("approval", 1)] {
        let t = evaluate(&m, &ids(&["a", "b"]), &ballots).unwrap();
        assert_eq!(winners(&t), ["a", "b"]);
        assert!(t.tie.is_some());
    }
}

#[test]
fn two_places_take_two_at_the_top_and_tie_with_three_at_the_cut() {
    let choices = ids(&["a", "b", "c"]);
    let two = approvals(&[(&["a", "b"], 3), (&["c"], 1)]);
    let t = evaluate(&places("approval", 2), &choices, &two).unwrap();
    assert_eq!(winners(&t), ["a", "b"]);
    assert!(t.tie.is_none());

    let three = approvals(&[(&["a", "b", "c"], 3)]);
    let t = evaluate(&places("approval", 2), &choices, &three).unwrap();
    assert_eq!(winners(&t), ["a", "b", "c"]);
    assert!(t.tie.is_some());

    // One is clearly in, two share the second place: three at the cut for two places.
    let behind = approvals(&[(&["a", "b", "c"], 2), (&["a"], 1)]);
    let t = evaluate(&places("approval", 2), &choices, &behind).unwrap();
    assert_eq!(winners(&t), ["a", "b", "c"]);
    let tie = t.tie.unwrap();
    assert_eq!((tie.choices, tie.places), (ids(&["b", "c"]), 1));
}

#[test]
fn every_method_that_counts_totals_takes_places() {
    let choices = ids(&["a", "b", "c"]);
    let cases = [
        ("plurality", singles(&[("a", 3), ("b", 2), ("c", 1)])),
        (
            "approval",
            approvals(&[(&["a", "b", "c"], 1), (&["a", "b"], 1), (&["a"], 1)]),
        ),
        ("score", vec![scores(&[("a", 3), ("b", 2), ("c", 1)])]),
        ("borda", vec![ranking(&["a", "b", "c"])]),
        (
            "systemic-consensing",
            vec![scores(&[("a", 1), ("b", 2), ("c", 3)])],
        ),
    ];
    for (word, ballots) in cases {
        let t = evaluate(&places(word, 2), &choices, &ballots).unwrap();
        assert_eq!(winners(&t), ["a", "b"], "{word}");
        assert!(t.tie.is_none() && t.note.is_empty(), "{word}");
        for bad in [0, -1] {
            assert_eq!(
                evaluate(&places(word, bad), &choices, &ballots),
                Err(Error::InvalidPlaces(bad)),
                "{word}"
            );
        }
    }
}

#[test]
fn the_other_methods_know_no_places() {
    let two = Arguments::new().with("places", 2);
    let all = methods();
    for word in [
        "availability",
        "consent",
        "instant-runoff",
        "majority",
        "schulze",
    ] {
        assert_eq!(
            all.get(word).unwrap().check_arguments(&two),
            Err(Error::UnknownArgument("places".into())),
            "{word}"
        );
    }
    let more = two.with("threshold-percent", 60);
    assert_eq!(
        all.get("supermajority").unwrap().check_arguments(&more),
        Err(Error::UnknownArgument("places".into()))
    );
}

#[test]
fn a_further_place_needs_support() {
    let choices = ids(&["a", "b", "c"]);
    let only_a = approvals(&[(&["a"], 3)]);
    let t = evaluate(&places("approval", 2), &choices, &only_a).unwrap();
    assert_eq!(winners(&t), ["a"]);
    assert!(t.tie.is_none());
    // A total of nothing or less fills no further place; the first place is as before.
    let mixed = [scores(&[("a", 5), ("b", 0), ("c", -3)])];
    let t = evaluate(&places("score", 3), &choices, &mixed).unwrap();
    assert_eq!(winners(&t), ["a"]);
}

#[test]
fn held_back_answers_are_measured_at_the_cut() {
    let choices = ids(&["a", "b", "c"]);
    // a = 9, b = 6, c = 2: the cut lies between b and c, four votes apart.
    let ballots = approvals(&[(&["a", "b", "c"], 2), (&["a", "b"], 4), (&["a"], 3)]);
    let m = places("approval", 2);
    let t = evaluate_with_held_back(&m, &choices, &ballots, 3).unwrap();
    assert_eq!(winners(&t), ["a", "b"]);
    let t = evaluate_with_held_back(&m, &choices, &ballots, 4).unwrap();
    assert_eq!(t.winners, ids(&[]));
    // A place that is still free can be taken by one held-back answer.
    let only_a = approvals(&[(&["a"], 5)]);
    let t = evaluate_with_held_back(&m, &choices, &only_a, 1).unwrap();
    assert_eq!(t.winners, ids(&[]));
    // Every choice has a place: nothing left to change.
    let t =
        evaluate_with_held_back(&m, &ids(&["a", "b"]), &approvals(&[(&["a", "b"], 5)]), 9).unwrap();
    assert_eq!(winners(&t), ["a", "b"]);
}
