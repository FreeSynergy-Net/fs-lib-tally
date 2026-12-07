//! A method implemented outside the crate: one object, one `register`, found by its word.
//! It builds its result with `Tally::new` and `OptionResult::new` (both structs are
//! `#[non_exhaustive]`, so a literal is not possible here).

use fs_tally::{
    Arguments, Ballot, DecisionMethod, Keyed, OptionResult, Refused, Result, Tally, evaluate,
    methods,
};

struct First;

impl Keyed for First {
    fn key(&self) -> &'static str {
        "first"
    }
}

impl DecisionMethod for First {
    fn accepts(&self, ballot: &Ballot) -> bool {
        matches!(ballot, Ballot::Single(_))
    }

    fn evaluate(&self, _a: &Arguments, choices: &[String], _ballots: &[Ballot]) -> Result<Tally> {
        let options = choices
            .iter()
            .zip(1u16..)
            .map(|(c, rank)| OptionResult::new(c.clone(), 0.0, rank))
            .collect();
        Ok(Tally::new(
            choices.first().cloned().into_iter().collect(),
            options,
            "first one wins",
        ))
    }
}

#[test]
fn a_method_of_a_foreign_crate_can_return_a_tally() {
    let mut all = methods();
    all.register(Box::new(First)).unwrap();
    let found = all.get("first").unwrap();
    let choices = vec!["a".to_owned(), "b".to_owned()];
    let t = evaluate(found, &Arguments::new(), &choices, &[]).unwrap();
    assert_eq!(t.winners, vec!["a".to_owned()]);
    assert_eq!(t.note, "first one wins");
    assert_eq!(t.options.len(), 2);
    assert_eq!((t.options[1].choice.as_str(), t.options[1].rank), ("b", 2));
    assert!(found.accepts(&Ballot::Single("a".into())));
    assert_eq!(
        all.register(Box::new(First)).err(),
        Some(Refused::Taken("first".into()))
    );
}
