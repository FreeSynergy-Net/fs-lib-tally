//! The leaves `tally.passed` and `tally.consensus`.
#![cfg(feature = "condition")]

use fs_interfaces::module::Value;
use fs_interfaces::object::{Answer, ConditionMaker, ConditionSpec, Registry, Router};
use fs_tally::condition::{facts, register};
use fs_tally::{Arguments, Ballot, Tally, evaluate, evaluate_with_held_back, methods};
use fs_types::Utc;

fn makers() -> Registry<dyn ConditionMaker> {
    let mut makers = Registry::new();
    register(&mut makers).unwrap();
    makers
}

fn spec(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.args = args.iter().map(|(k, v)| Value::new(k, v)).collect();
    s
}

async fn ask(stored: &ConditionSpec, about: &[Value]) -> Answer {
    let makers = makers();
    let bound = stored.about(about).unwrap();
    let made = makers
        .get(&bound.kind)
        .unwrap()
        .make(&bound, &makers)
        .unwrap();
    made.fulfilled(&Router::new(), Utc::from_millis(0)).await
}

fn choices() -> Vec<String> {
    vec!["a".into(), "b".into()]
}

fn singles(picks: &[&str]) -> Vec<Ballot> {
    picks.iter().map(|p| Ballot::Single((*p).into())).collect()
}

fn count(word: &str, ballots: &[Ballot]) -> Tally {
    let methods = methods();
    let method = methods.get(word).unwrap();
    evaluate(method, &Arguments::new(), &choices(), ballots).unwrap()
}

async fn both(about: &[Value], args: &[(&str, &str)]) -> (Answer, Answer) {
    (
        ask(&spec("tally.passed", args), about).await,
        ask(&spec("tally.consensus", args), about).await,
    )
}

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
        let takes = |s: &ConditionSpec| maker.make(s, &makers).is_ok();
        let fact = ("about.tally.ballots", "1");
        for good in [spec(key, &[]), spec(key, &[("choice", "a"), fact])] {
            assert!(takes(&good), "{key}");
            let mut unknown = good.clone();
            unknown
                .args
                .push(Value::new("fs-argument-nobody-takes", "1"));
            assert!(!takes(&unknown), "{key}: an unknown argument");
            let mut with_part = good.clone();
            with_part.parts.push(good.clone());
            assert!(!takes(&with_part), "{key}: a part");
            for argument in &good.args {
                let mut twice = good.clone();
                twice.args.push(argument.clone());
                assert!(!takes(&twice), "{key}: {} twice", argument.path);
            }
        }
        assert!(!takes(&spec(key, &[("choice", "")])), "{key}");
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
async fn a_tie_passes_nobody() {
    let ballots = singles(&["yes", "no", "yes", "no"]);
    let choices = vec!["yes".to_owned(), "no".to_owned()];
    let methods = methods();
    let method = methods.get("plurality").unwrap();
    let tally = evaluate(method, &Arguments::new(), &choices, &ballots).unwrap();
    assert!(tally.tied && tally.winners == choices);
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
        assert!(tally.tied && tally.winners.len() == 2, "{word}");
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
        assert!(!tally.tied && tally.winners.len() == 2, "{word}");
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
    assert!(tally.tied);
    for args in [&[][..], &[("choice", "a")], &[("choice", "b")]] {
        let about = facts(&tally, &ballots, 0, true);
        assert_eq!(both(&about, args).await, (Answer::No, Answer::No));
        let about = facts(&tally, &ballots, 1, true);
        assert_eq!(both(&about, args).await, (Answer::Open, Answer::Open));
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
    let tied = ("about.tally.tied", "false");
    let closed = ("about.tally.closed", "true");
    let facts_of = |case: &[(&str, &str)]| -> Vec<Value> {
        case.iter().map(|(k, v)| Value::new(k, v)).collect()
    };
    // The whole row is readable; each broken one differs from it in one place.
    let whole = facts_of(&[ballots, held, tied, closed, winner]);
    assert_eq!(both(&whole, &[]).await, (Answer::Yes, Answer::Yes));
    let broken: [&[(&str, &str)]; 9] = [
        &[held, tied, closed, winner],
        &[ballots, tied, closed, winner],
        &[ballots, held, closed, winner],
        &[ballots, held, tied, winner],
        &[ballots, held, ("about.tally.tied", "no"), closed, winner],
        &[ballots, held, tied, ("about.tally.closed", "1"), winner],
        &[ballots, held, tied, closed, ("about.tally.winner.a", "2")],
        &[ballots, held, tied, closed, ("about.tally.winner.a", "x")],
        &[("about.tally.ballots", "-1"), held, tied, closed, winner],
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
        closed,
        ("about.tally.winner.a", "0"),
    ]);
    assert_eq!(
        ask(&spec("tally.consensus", &[]), &nobody).await,
        Answer::Open
    );
}
