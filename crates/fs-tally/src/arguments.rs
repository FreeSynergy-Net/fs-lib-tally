//! The parameters of a method, handed in with every count.
//!
//! Pattern: Value object – named whole numbers; the method that gets them checks them.

use std::collections::BTreeMap;

use crate::{Error, Result};

/// The named numbers of one decision, for example `threshold-percent` of a supermajority.
/// Empty for a method without parameters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arguments(BTreeMap<String, i64>);

impl Arguments {
    /// No arguments.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// These arguments with `name` set to `value`; a name given again replaces its value.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: i64) -> Self {
        self.0.insert(name.into(), value);
        self
    }

    /// The value of `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<i64> {
        self.0.get(name).copied()
    }

    /// Refuses every argument whose name is not in `known`.
    ///
    /// # Errors
    /// [`Error::UnknownArgument`] with the first name that is not known.
    pub fn only(&self, known: &[&str]) -> Result<()> {
        match self.0.keys().find(|name| !known.contains(&name.as_str())) {
            Some(name) => Err(Error::UnknownArgument(name.clone())),
            None => Ok(()),
        }
    }
}
