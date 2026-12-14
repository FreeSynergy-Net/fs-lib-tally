//! `check` says why one ballot is refused, for every method of the registry.
mod common;
use common::{ids, multi, ranking, scores, single};
use fs_lib_tally::{Arguments, Ballot, Error, evaluate, methods};

/// One good ballot per ballot form, and the empty one of each list form.
fn all_forms() -> [Ballot; 4] {
    [
        single("a"),
        multi(&["a"]),
        ranking(&["a"]),
        scores(&[("a", 1)]),
    ]
}

/// The form every word takes.
const FORMS: [(&str, &str); 11] = [
    ("approval", "multiple"),
    ("availability", "scores"),
    ("borda", "ranking"),
    ("consent", "scores"),
    ("instant-runoff", "ranking"),
    ("majority", "single"),
    ("plurality", "single"),
    ("schulze", "ranking"),
    ("score", "scores"),
    ("supermajority", "single"),
    ("systemic-consensing", "scores"),
];

#[test]
fn every_method_takes_one_form_and_refuses_the_others_by_name() {
    let c = ids(&["a", "b"]);
    let all = methods();
    for (word, form) in FORMS {
        let m = all.get(word).unwrap();
        for ballot in all_forms() {
            let said = m.check(&Arguments::new(), &c, &ballot);
            if ballot.kind() == form {
                assert_eq!(said, Ok(()), "{word}");
            } else {
                assert!(
                    matches!(&said, Err(Error::WrongBallot { ballot: b, .. }) if b == ballot.kind()),
                    "{word}: {said:?}"
                );
            }
        }
    }
}

#[test]
fn unknown_and_doubled_choices_and_scores_outside_the_range() {
    let c = ids(&["a", "b"]);
    let all = methods();
    let none = Arguments::new();
    let check = |word: &str, ballot: Ballot| all.get(word).unwrap().check(&none, &c, &ballot);
    let twice = Err(Error::InvalidBallot("a choice appears twice".into()));
    assert_eq!(check("plurality", single("z")), Err(Error::UnknownChoice));
    assert_eq!(check("approval", multi(&["z"])), Err(Error::UnknownChoice));
    assert_eq!(check("approval", multi(&["a", "a"])), twice);
    assert_eq!(check("borda", ranking(&["b", "b"])), twice);
    assert_eq!(check("score", scores(&[("a", 1), ("a", 2)])), twice);
    assert_eq!(check("score", scores(&[("a", i32::MIN)])), Ok(()));
    for (word, lo, hi) in [
        ("availability", 0, 2),
        ("consent", 0, 1),
        ("systemic-consensing", 0, 10),
    ] {
        let outside = Err(Error::InvalidBallot(format!(
            "a score is outside {lo}..={hi}"
        )));
        for ok in [lo, hi] {
            assert_eq!(check(word, scores(&[("a", ok)])), Ok(()), "{word}");
        }
        for bad in [lo - 1, hi + 1] {
            assert_eq!(check(word, scores(&[("a", bad)])), outside, "{word}");
        }
    }
}

#[test]
fn an_empty_ballot_of_the_wrong_form_is_still_refused() {
    let c = ids(&["a"]);
    let all = methods();
    let m = all.get("plurality").unwrap();
    assert!(matches!(
        evaluate(m, &Arguments::new(), &c, &[Ballot::Multiple(vec![])]),
        Err(Error::WrongBallot { .. })
    ));
}

#[test]
fn no_choices_is_said_before_anything_about_a_ballot() {
    let all = methods();
    let m = all.get("plurality").unwrap();
    assert_eq!(
        evaluate(m, &Arguments::new(), &[], &[single("a")]),
        Err(Error::NoChoices)
    );
}
