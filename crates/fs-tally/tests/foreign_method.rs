//! A method implemented outside the crate: one object, one `register`, found by its word.
//! It builds its result with `Tally::new` and `OptionResult::new` (both structs are
//! `#[non_exhaustive]`, so a literal is not possible here).

use fs_tally::{
    Arguments, Ballot, DecisionMethod, Error, Keyed, OptionResult, Refused, Result, Tally,
    evaluate, methods,
};

struct First;

impl Keyed for First {
    fn key(&self) -> &'static str {
        "first"
    }
}

impl DecisionMethod for First {
    fn check(&self, _a: &Arguments, _choices: &[String], ballot: &Ballot) -> Result<()> {
        match ballot {
            Ballot::Single(_) => Ok(()),
            _ => Err(Error::InvalidBallot("only a single choice".into())),
        }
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
    // `evaluate` asks the method's own check for every ballot, the empty one included.
    for refused in [Ballot::Multiple(vec![]), Ballot::Ranking(choices.clone())] {
        let ballots = [Ballot::Single("a".into()), refused];
        assert_eq!(
            evaluate(found, &Arguments::new(), &choices, &ballots),
            Err(Error::InvalidBallot("only a single choice".into()))
        );
    }
    assert_eq!(
        all.register(Box::new(First)).err(),
        Some(Refused::Taken("first".into()))
    );
}
