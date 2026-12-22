//! What both test files of the leaves share: a leaf made, bound to facts and asked.
#![allow(dead_code)] // each test file takes what it needs

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{Answer, ConditionMaker, ConditionSpec, Registry, Router};
use fs_kernel_types::Utc;
use fs_tally::condition::register;
use fs_tally::{Arguments, Ballot, Tally, evaluate, methods};

pub fn makers() -> Registry<dyn ConditionMaker> {
    let mut makers = Registry::new();
    register(&mut makers).unwrap();
    makers
}

pub fn spec(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.args = args.iter().map(|(k, v)| Value::new(k, v)).collect();
    s
}

pub async fn ask(stored: &ConditionSpec, about: &[Value]) -> Answer {
    let makers = makers();
    let bound = stored.about(about).unwrap();
    let made = makers
        .get(bound.kind())
        .unwrap()
        .make(&bound, &makers)
        .unwrap();
    made.fulfilled(&Router::new(), Utc::from_millis(0)).await
}

pub fn choices() -> Vec<String> {
    vec!["a".into(), "b".into()]
}

pub fn singles(picks: &[&str]) -> Vec<Ballot> {
    picks.iter().map(|p| Ballot::Single((*p).into())).collect()
}

pub fn count(word: &str, ballots: &[Ballot]) -> Tally {
    let methods = methods();
    let method = methods.get(word).unwrap();
    evaluate(method, &Arguments::new(), &choices(), ballots).unwrap()
}

pub async fn both(about: &[Value], args: &[(&str, &str)]) -> (Answer, Answer) {
    (
        ask(&spec("tally.passed", args), about).await,
        ask(&spec("tally.consensus", args), about).await,
    )
}
