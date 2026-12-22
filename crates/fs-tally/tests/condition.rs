//! The leaves `tally.passed` and `tally.consensus`.
#![cfg(feature = "condition")]

mod leaves;

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{Answer, ConditionSpec};
use fs_tally::condition::facts;
use fs_tally::{Arguments, Ballot, evaluate_with_held_back, methods};
use leaves::{ask, both, choices, count, makers, singles, spec};

/// Every leaf the registry holds, so a new one is checked without being listed here. The rows are those of the
/// contract kit `fs_module::check_leaf_maker` (0.5.5, not in the registry yet; a library takes no git crate): use the
/// kit once it is published.
#[test]
fn every_registered_leaf_refuses_what_it_does_not_take() {
    let makers = makers();
    let mut seen = 0;
    for key in makers.keys() {
        seen += 1;
        let maker = makers.get(key).unwrap();
        // Every description reaches a maker only through `about`, which refuses some by itself.
        let takes = |s: &ConditionSpec, facts: &[Value]| {
            s.about(facts)
                .is_ok_and(|bound| maker.make(&bound, &makers).is_ok())
        };
        let fact = [Value::new("about.tally.ballots", "1")];
        for (good, facts) in [
            (spec(key, &[]), &[][..]),
            (spec(key, &[("choice", "a")]), &fact[..]),
        ] {
            assert!(takes(&good, facts), "{key}");
            let mut unknown = good.clone();
            unknown
                .args
                .push(Value::new("fs-argument-nobody-takes", "1"));
            assert!(!takes(&unknown, facts), "{key}: an unknown argument");
            let mut with_part = good.clone();
            with_part.parts.push(good.clone());
            assert!(!takes(&with_part, facts), "{key}: a part");
            for argument in &good.args {
                let mut twice = good.clone();
                twice.args.push(argument.clone());
                assert!(!takes(&twice, facts), "{key}: {} twice", argument.path);
            }
            for fact in facts {
                let twice = [fact.clone(), fact.clone()];
                assert!(!takes(&good, &twice), "{key}: {} twice", fact.path);
                let mut stored = good.clone();
                stored.args.push(fact.clone());
                assert!(!takes(&stored, &[]), "{key}: {} stored", fact.path);
            }
        }
        assert!(!takes(&spec(key, &[("choice", "")]), &[]), "{key}");
    }
    assert_eq!(seen, 2);
}

#[tokio::test]
async fn closed_without_a_winner_is_no_and_no_facts_are_open() {
    let split = singles(&["a", "b"]);
    let tally = count("majority", &split);
    assert_eq!(tally.winners, Vec::<String>::new());
    for args in [&[][..], &[("choice", "a")][..]] {
        let (open, no) = ((Answer::Open, Answer::Open), (Answer::No, Answer::No));
        assert_eq!(both(&facts(&tally, &split, 0, true), args).await, no);
        assert_eq!(both(&facts(&tally, &split, 0, false), args).await, open);
        // An answer not seen yet could still make a winner.
        assert_eq!(both(&facts(&tally, &split, 1, true), args).await, open);
        assert_eq!(both(&[], args).await, open);
    }
}

#[tokio::test]
async fn a_running_count_is_open_whatever_it_says() {
    for ballots in [singles(&["a", "a", "a"]), singles(&["a", "b"])] {
        for word in ["majority", "plurality"] {
            let about = facts(&count(word, &ballots), &ballots, 0, false);
            for args in [&[][..], &[("choice", "b")][..]] {
                assert_eq!(both(&about, args).await, (Answer::Open, Answer::Open));
            }
        }
    }
}

#[tokio::test]
async fn passed_follows_the_method_and_consensus_needs_every_ballot() {
    let two_of_three = singles(&["a", "a", "b"]);
    let about = facts(&count("majority", &two_of_three), &two_of_three, 0, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::No));
    assert_eq!(
        both(&about, &[("choice", "a")]).await,
        (Answer::Yes, Answer::No)
    );
    assert_eq!(
        both(&about, &[("choice", "b")]).await,
        (Answer::No, Answer::No)
    );

    let all = singles(&["a", "a"]);
    let about = facts(&count("majority", &all), &all, 0, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Yes));
}

#[tokio::test]
async fn an_approval_everybody_gave_is_a_consensus_also_beside_another_winner_less() {
    let ballots = vec![
        Ballot::Multiple(vec!["a".into(), "b".into()]),
        Ballot::Multiple(vec!["a".into()]),
        // Says nothing, is not counted.
        Ballot::Multiple(Vec::new()),
    ];
    let about = facts(&count("approval", &ballots), &ballots, 0, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Yes));
}

#[tokio::test]
async fn a_held_back_answer_keeps_unanimity_open() {
    let ballots = singles(&["a", "a", "a"]);
    let methods = methods();
    let method = methods.get("majority").unwrap();
    let tally =
        evaluate_with_held_back(method, &Arguments::new(), &choices(), &ballots, 1).unwrap();
    let about = facts(&tally, &ballots, 1, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));
}

#[tokio::test]
async fn scores_and_rankings_say_no_consensus_by_themselves() {
    let consent = vec![Ballot::Scores(vec![("a".into(), 0), ("b".into(), 1)])];
    let about = facts(&count("consent", &consent), &consent, 0, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));

    let ranked = vec![Ballot::Ranking(vec!["a".into()])];
    let about = facts(&count("schulze", &ranked), &ranked, 0, true);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));
}

#[tokio::test]
async fn unreadable_facts_are_open() {
    let winner = ("about.tally.winner.a", "1");
    let held = ("about.tally.held-back", "0");
    let ballots = ("about.tally.ballots", "1");
    let tied = ("about.tally.tied", "0");
    let left = ("about.tally.places-left", "0");
    let closed = ("about.tally.closed", "true");
    let facts_of = |case: &[(&str, &str)]| -> Vec<Value> {
        case.iter().map(|(k, v)| Value::new(k, v)).collect()
    };
    // The whole row is readable; each broken one differs from it in one place.
    let whole = facts_of(&[ballots, held, tied, left, closed, winner]);
    assert_eq!(both(&whole, &[]).await, (Answer::Yes, Answer::Yes));
    let two = ("about.tally.tied", "2");
    let one = ("about.tally.places-left", "1");
    let a = ("about.tally.at-cut.a", "");
    let b = ("about.tally.at-cut.b", "");
    let other = ("about.tally.winner.b", "1");
    let broken: [&[(&str, &str)]; 15] = [
        &[held, tied, left, closed, winner],
        &[ballots, tied, left, closed, winner],
        &[ballots, held, left, closed, winner],
        &[ballots, held, tied, closed, winner],
        &[ballots, held, tied, left, winner],
        &[
            ballots,
            held,
            ("about.tally.tied", "no"),
            left,
            closed,
            winner,
        ],
        &[
            ballots,
            held,
            tied,
            left,
            ("about.tally.closed", "1"),
            winner,
        ],
        &[
            ballots,
            held,
            tied,
            left,
            closed,
            ("about.tally.winner.a", "2"),
        ],
        &[
            ballots,
            held,
            tied,
            left,
            closed,
            ("about.tally.winner.a", "x"),
        ],
        &[
            ("about.tally.ballots", "-1"),
            held,
            tied,
            left,
            closed,
            winner,
        ],
        // A tie that does not add up: a name missing, no tie but places or names, no fewer places, no winner.
        &[ballots, held, two, one, closed, winner, other, a],
        &[ballots, held, tied, one, closed, winner],
        &[ballots, held, tied, left, closed, winner, a],
        &[
            ballots,
            held,
            two,
            ("about.tally.places-left", "2"),
            closed,
            winner,
            other,
            a,
            b,
        ],
        &[ballots, held, two, one, closed, winner, a, b],
    ];
    for case in broken {
        let about = facts_of(case);
        assert_eq!(
            both(&about, &[]).await,
            (Answer::Open, Answer::Open),
            "{case:?}"
        );
    }
    // A winner of nobody is no consensus.
    let nobody = facts_of(&[
        ("about.tally.ballots", "0"),
        held,
        tied,
        left,
        closed,
        ("about.tally.winner.a", "0"),
    ]);
    assert_eq!(
        ask(&spec("tally.consensus", &[]), &nobody).await,
        Answer::Open
    );
}
