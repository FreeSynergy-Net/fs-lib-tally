//! The makers of the two leaves.
//!
//! Pattern: Factory Method in a Registry – one generic maker, one registration per leaf.

use std::marker::PhantomData;

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::{
    Bound, Condition, ConditionMaker, Keyed, Makers, Refused, Registry,
};

use super::leaf::{Consensus, Leaf, Passed, Test};

struct Maker<T: Test>(PhantomData<fn() -> T>);

impl<T: Test> Keyed for Maker<T> {
    fn key(&self) -> &'static str {
        T::KEY
    }
}

fn bad(detail: &str) -> Refusal {
    Refusal::from_wire("bad-arguments", 400, detail, None)
}

impl<T: Test> ConditionMaker for Maker<T> {
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    fn make(&self, bound: &Bound, _makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        if !bound.parts().is_empty() {
            return Err(bad("a tally leaf has no parts"));
        }
        let mut choice = None;
        for a in bound.args() {
            if a.path != "choice" {
                return Err(bad("a tally leaf takes only `choice`"));
            }
            if choice.replace(a.text.clone()).is_some() {
                return Err(bad("an argument of a tally leaf is given once"));
            }
        }
        if choice.as_deref() == Some("") {
            return Err(bad("`choice` names a choice"));
        }
        Ok(Box::new(Leaf::<T> {
            test: PhantomData,
            choice,
            about: bound
                .facts()
                .iter()
                .map(|f| (f.path.clone(), f.text.clone()))
                .collect(),
        }))
    }
}

/// Adds `tally.passed` and `tally.consensus` to a registry of condition makers. Both take one optional argument,
/// `choice`.
///
/// # Errors
/// One of the two keys is taken already.
pub fn register(makers: &mut Registry<dyn ConditionMaker>) -> Result<(), Refused> {
    makers.register(Box::new(Maker::<Passed>(PhantomData)))?;
    makers.register(Box::new(Maker::<Consensus>(PhantomData)))?;
    Ok(())
}
