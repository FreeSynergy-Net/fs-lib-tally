//! The makers of the two leaves.
//!
//! Pattern: Factory Method in a Registry – one generic maker, one registration per leaf.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{
    ABOUT, Condition, ConditionMaker, ConditionSpec, Keyed, Refused, Registry,
};

use super::leaf::{Consensus, Leaf, Passed, Test};

struct Maker<T: Test>(PhantomData<fn() -> T>);

impl<T: Test> Keyed for Maker<T> {
    fn key(&self) -> &'static str {
        T::KEY
    }
}

fn bad(detail: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, detail)
}

impl<T: Test> ConditionMaker for Maker<T> {
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    fn make(
        &self,
        spec: &ConditionSpec,
        _makers: &Registry<dyn ConditionMaker>,
    ) -> Result<Box<dyn Condition>, Refusal> {
        if !spec.parts.is_empty() {
            return Err(bad("a tally leaf has no parts"));
        }
        let mut choice = None;
        let mut about = BTreeMap::new();
        for a in &spec.args {
            let twice = match a.path.as_str() {
                "choice" => choice.replace(a.text.clone()).is_some(),
                p if p.starts_with(ABOUT) => about.insert(a.path.clone(), a.text.clone()).is_some(),
                _ => return Err(bad("a tally leaf takes only `choice`")),
            };
            if twice {
                return Err(bad("an argument of a tally leaf is given once"));
            }
        }
        if choice.as_deref() == Some("") {
            return Err(bad("`choice` names a choice"));
        }
        Ok(Box::new(Leaf::<T> {
            test: PhantomData,
            choice,
            about,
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
