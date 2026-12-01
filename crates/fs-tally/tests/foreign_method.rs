//! A method implemented outside the crate builds its result with `Tally::new` and `OptionResult::new`
//! (both structs are `#[non_exhaustive]`, so a literal is not possible here).

use fs_tally::{Ballot, DecisionMethod, OptionResult, Result, Tally};

struct First;

impl DecisionMethod for First {
    fn accepts(&self, ballot: &Ballot) -> bool {
        matches!(ballot, Ballot::Single(_))
    }

    fn evaluate(&self, choices: &[String], _ballots: &[Ballot]) -> Result<Tally> {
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
    let choices = vec!["a".to_owned(), "b".to_owned()];
    let t = First.evaluate(&choices, &[]).unwrap();
    assert_eq!(t.winners, vec!["a".to_owned()]);
    assert_eq!(t.note, "first one wins");
    assert_eq!(t.options.len(), 2);
    assert_eq!((t.options[1].choice.as_str(), t.options[1].rank), ("b", 2));
    assert!(First.accepts(&Ballot::Single("a".into())));
}
