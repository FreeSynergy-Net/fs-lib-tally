//! The registry of the methods and the two ways to count with one.
//!
//! Pattern: Registry – word -> method object (`fs-kernel-registry`).

use fs_kernel_registry::Registry;

use crate::method::{
    Approval, Availability, Borda, Consent, DecisionMethod, InstantRunoff, Majority, Plurality,
    Schulze, Score, Supermajority, SystemicConsensing, need_choices,
};
use crate::{Arguments, Ballot, Result, Tally};

/// The methods of this library under their words: `approval`, `availability` (date poll),
/// `borda`, `consent`, `instant-runoff`, `majority`, `plurality`, `schulze`, `score`, `supermajority`,
/// `systemic-consensing`. A caller may register further methods in the registry it gets.
///
/// # Panics
/// Only if two methods of this library had the same word; the tests build the registry.
#[must_use]
pub fn methods() -> Registry<dyn DecisionMethod> {
    let own: [Box<dyn DecisionMethod>; 11] = [
        Box::new(Approval),
        Box::new(Availability),
        Box::new(Borda),
        Box::new(Consent),
        Box::new(InstantRunoff),
        Box::new(Majority),
        Box::new(Plurality),
        Box::new(Schulze),
        Box::new(Score),
        Box::new(Supermajority),
        Box::new(SystemicConsensing),
    ];
    let mut registry = Registry::new();
    for method in own {
        registry
            .register(method)
            .expect("the words of the library's methods are distinct");
    }
    registry
}

/// Checks every ballot with the method and returns those that say something: a ballot with no
/// content is not a ballot, whatever the method; one the method refuses is an error, empty or not.
fn checked(
    method: &dyn DecisionMethod,
    arguments: &Arguments,
    choices: &[String],
    ballots: &[Ballot],
) -> Result<Vec<Ballot>> {
    method.check_arguments(arguments)?;
    need_choices(choices)?;
    for ballot in ballots {
        method.check(arguments, choices, ballot)?;
    }
    Ok(ballots.iter().filter(|b| !b.is_empty()).cloned().collect())
}

/// Evaluates `ballots` under `method`; ballots with no content are left out.
///
/// # Errors
/// See [`DecisionMethod::check_arguments`], [`DecisionMethod::check`] and
/// [`DecisionMethod::evaluate`].
pub fn evaluate(
    method: &dyn DecisionMethod,
    arguments: &Arguments,
    choices: &[String],
    ballots: &[Ballot],
) -> Result<Tally> {
    let ballots = checked(method, arguments, choices, ballots)?;
    method.evaluate(arguments, choices, &ballots)
}

/// Like [`evaluate`], but `held_back` answers are known to exist and are not in `ballots`.
/// When they could change a decided result, `winners` is emptied and `note` says so; options
/// and ranks stay.
///
/// # Errors
/// See [`DecisionMethod::evaluate`].
pub fn evaluate_with_held_back(
    method: &dyn DecisionMethod,
    arguments: &Arguments,
    choices: &[String],
    ballots: &[Ballot],
    held_back: usize,
) -> Result<Tally> {
    let ballots = checked(method, arguments, choices, ballots)?;
    let mut tally = method.evaluate(arguments, choices, &ballots)?;
    if held_back > 0
        && !tally.winners.is_empty()
        && method.held_back_can_change(arguments, &tally, ballots.len(), held_back)
    {
        tally.winners.clear();
        tally.tied = false;
        tally.note = format!(
            "{held_back} held-back answers could change the result, so it is not decided yet."
        );
    }
    Ok(tally)
}
