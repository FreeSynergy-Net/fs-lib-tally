//! The strategy trait every method implements.
//!
//! Pattern: Strategy in a Registry – one implementation per method, found by its word.

use fs_kernel_registry::Keyed;

use crate::{Arguments, Ballot, Result, Tally};

/// Pattern: Strategy in a Registry – one way of deciding behind one interface, found by its word ([`Keyed::key`]).
///
/// One way of deciding. Pure: same arguments and ballots, same [`Tally`], in any order.
/// A new method is one object that implements this plus one `register` call.
pub trait DecisionMethod: Keyed + Send + Sync {
    /// Whether this ballot form fits the method.
    fn accepts(&self, ballot: &Ballot) -> bool;

    /// Checks the arguments of this method. The default takes none.
    ///
    /// # Errors
    /// [`Error::UnknownArgument`](crate::Error::UnknownArgument), `MissingArgument`, or what the
    /// method says about a value (`InvalidThreshold`).
    fn check_arguments(&self, arguments: &Arguments) -> Result<()> {
        arguments.only(&[])
    }

    /// The lowest and highest score a ballot may give, where the method fixes them itself.
    /// `None` means the method sets no bounds.
    fn range(&self) -> Option<(i32, i32)> {
        None
    }

    /// Evaluates `ballots` over `choices`. [`evaluate`](crate::evaluate) calls
    /// [`check_arguments`](Self::check_arguments) first; a method without parameters does not
    /// look at `arguments` here.
    ///
    /// # Errors
    /// [`Error::NoChoices`](crate::Error::NoChoices), `WrongBallot`, `UnknownChoice`,
    /// `InvalidBallot`, or the errors of [`check_arguments`](Self::check_arguments).
    fn evaluate(
        &self,
        arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally>;

    /// Whether `held_back` answers, kept out of `ballots` (which has `ballots` entries), could
    /// still change the decided `tally`. The default is conservative: any held-back answer can.
    /// Methods override it only where the bound is provable with integer arithmetic.
    fn held_back_can_change(
        &self,
        _arguments: &Arguments,
        _tally: &Tally,
        _ballots: usize,
        held_back: usize,
    ) -> bool {
        held_back > 0
    }
}
