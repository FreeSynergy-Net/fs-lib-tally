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
async fn no_winner_and_no_facts_are_open() {
    let split = singles(&["a", "b"]);
    let tally = count("majority", &split);
    assert_eq!(tally.winners, Vec::<String>::new());
    for args in [&[][..], &[("choice", "a")][..]] {
        let open = (Answer::Open, Answer::Open);
        assert_eq!(both(&facts(&tally, &split, 0), args).await, open);
        assert_eq!(both(&[], args).await, open);
    }
}

#[tokio::test]
async fn passed_follows_the_method_and_consensus_needs_every_ballot() {
    let two_of_three = singles(&["a", "a", "b"]);
    let about = facts(&count("majority", &two_of_three), &two_of_three, 0);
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
    let about = facts(&count("majority", &all), &all, 0);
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
    let about = facts(&count("approval", &ballots), &ballots, 0);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Yes));
}

#[tokio::test]
async fn a_held_back_answer_keeps_unanimity_open() {
    let ballots = singles(&["a", "a", "a"]);
    let methods = methods();
    let method = methods.get("majority").unwrap();
    let tally =
        evaluate_with_held_back(method, &Arguments::new(), &choices(), &ballots, 1).unwrap();
    let about = facts(&tally, &ballots, 1);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));
}

#[tokio::test]
async fn scores_and_rankings_say_no_consensus_by_themselves() {
    let consent = vec![Ballot::Scores(vec![("a".into(), 0), ("b".into(), 1)])];
    let about = facts(&count("consent", &consent), &consent, 0);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));

    let ranked = vec![Ballot::Ranking(vec!["a".into()])];
    let about = facts(&count("schulze", &ranked), &ranked, 0);
    assert_eq!(both(&about, &[]).await, (Answer::Yes, Answer::Open));
}

#[tokio::test]
async fn unreadable_facts_are_open() {
    let winner = ("about.tally.winner.a", "1");
    let held = ("about.tally.held-back", "0");
    let ballots = ("about.tally.ballots", "1");
    let broken: [&[(&str, &str)]; 5] = [
        &[held, winner],
        &[ballots, winner],
        &[ballots, held, ("about.tally.winner.a", "2")],
        &[ballots, held, ("about.tally.winner.a", "x")],
        &[("about.tally.ballots", "-1"), held, winner],
    ];
    for case in broken {
        let about: Vec<Value> = case.iter().map(|(k, v)| Value::new(k, v)).collect();
        assert_eq!(
            both(&about, &[]).await,
            (Answer::Open, Answer::Open),
            "{case:?}"
        );
    }
    // A winner of nobody is no consensus.
    let nobody = [
        Value::new("about.tally.ballots", "0"),
        Value::new(held.0, held.1),
        Value::new("about.tally.winner.a", "0"),
    ];
    assert_eq!(
        ask(&spec("tally.consensus", &[]), &nobody).await,
        Answer::Open
    );
}
