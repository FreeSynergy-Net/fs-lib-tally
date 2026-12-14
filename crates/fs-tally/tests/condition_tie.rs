//! The leaves over a result with a tie, and over several winners that are none.
#![cfg(feature = "condition")]

mod leaves;

use fs_interfaces::object::Answer;
use fs_lib_tally::condition::facts;
use fs_lib_tally::{Arguments, Ballot, evaluate, methods};
use leaves::{ask, both, choices, count, singles, spec};

#[tokio::test]
async fn a_tie_passes_nobody() {
    let ballots = singles(&["yes", "no", "yes", "no"]);
    let choices = vec!["yes".to_owned(), "no".to_owned()];
    let methods = methods();
    let method = methods.get("plurality").unwrap();
    let tally = evaluate(method, &Arguments::new(), &choices, &ballots).unwrap();
    assert!(tally.tie.is_some() && tally.winners == choices);
    let about = facts(&tally, &ballots, 0, true);
    for args in [&[][..], &[("choice", "yes")], &[("choice", "no")]] {
        assert_eq!(both(&about, args).await, (Answer::No, Answer::No));
    }
    // With answers held back a tie is not final.
    let about = facts(&tally, &ballots, 1, true);
    assert_eq!(ask(&spec("tally.passed", &[]), &about).await, Answer::Open);
}

#[tokio::test]
async fn every_method_that_lists_all_tied_says_so() {
    let rank = |v: &[&str]| Ballot::Ranking(v.iter().map(|c| (*c).into()).collect());
    let score = |a, b| Ballot::Scores(vec![("a".into(), a), ("b".into(), b)]);
    let one = |c: &str| Ballot::Multiple(vec![c.into()]);
    let tied = [
        ("approval", vec![one("a"), one("b")]),
        ("borda", vec![rank(&["a", "b"]), rank(&["b", "a"])]),
        ("schulze", vec![rank(&["a", "b"]), rank(&["b", "a"])]),
        ("score", vec![score(1, 1)]),
        ("systemic-consensing", vec![score(1, 1)]),
    ];
    for (word, ballots) in tied {
        let tally = count(word, &ballots);
        assert!(tally.tie.is_some() && tally.winners.len() == 2, "{word}");
        let about = facts(&tally, &ballots, 0, true);
        assert_eq!(ask(&spec("tally.passed", &[]), &about).await, Answer::No);
    }
}

#[tokio::test]
async fn several_real_winners_all_pass() {
    let both_of_them = Ballot::Multiple(vec!["a".into(), "b".into()]);
    let approval = vec![both_of_them.clone(), both_of_them];
    let consent = vec![Ballot::Scores(vec![("a".into(), 0), ("b".into(), 0)])];
    let two_places = Arguments::new().with("places", 2);
    for (word, arguments, ballots) in [
        ("approval", two_places, approval),
        ("consent", Arguments::new(), consent),
    ] {
        let methods = methods();
        let method = methods.get(word).unwrap();
        let tally = evaluate(method, &arguments, &choices(), &ballots).unwrap();
        assert!(tally.tie.is_none() && tally.winners.len() == 2, "{word}");
        let about = facts(&tally, &ballots, 0, true);
        for choice in ["a", "b"] {
            let passed = spec("tally.passed", &[("choice", choice)]);
            assert_eq!(ask(&passed, &about).await, Answer::Yes, "{word}");
        }
    }
}

/// One place, everybody approved both: unanimous, yet neither has won over the other.
#[tokio::test]
async fn consensus_answers_a_tie_like_passed() {
    let both_of_them = Ballot::Multiple(vec!["a".into(), "b".into()]);
    let ballots = vec![both_of_them.clone(), both_of_them];
    let tally = count("approval", &ballots);
    assert!(tally.tie.is_some());
    for args in [&[][..], &[("choice", "a")], &[("choice", "b")]] {
        let about = facts(&tally, &ballots, 0, true);
        assert_eq!(both(&about, args).await, (Answer::No, Answer::No));
        let about = facts(&tally, &ballots, 1, true);
        assert_eq!(both(&about, args).await, (Answer::Open, Answer::Open));
    }
}

/// Two places, a = 3, b = 2, c = 2: a has its place, only b and c share the one that is left.
#[tokio::test]
async fn a_clear_first_passes_while_the_cut_is_tied() {
    let three: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
    let all = Ballot::Multiple(three.clone());
    let ballots = vec![all.clone(), all, Ballot::Multiple(vec!["a".into()])];
    let methods = methods();
    let method = methods.get("approval").unwrap();
    let two = Arguments::new().with("places", 2);
    let tally = evaluate(method, &two, &three, &ballots).unwrap();
    let closed = facts(&tally, &ballots, 0, true);
    let passed = |c| spec("tally.passed", &[("choice", c)]);
    assert_eq!(ask(&passed("a"), &closed).await, Answer::Yes);
    for tied in ["b", "c"] {
        assert_eq!(ask(&passed(tied), &closed).await, Answer::No);
        let held = facts(&tally, &ballots, 1, true);
        assert_eq!(ask(&passed(tied), &held).await, Answer::Open);
    }
    // Who all passed is not settled, and a tie is no consensus: not even of the clear first.
    assert_eq!(both(&closed, &[]).await, (Answer::No, Answer::No));
    let consensus = spec("tally.consensus", &[("choice", "a")]);
    assert_eq!(ask(&consensus, &closed).await, Answer::No);
}
