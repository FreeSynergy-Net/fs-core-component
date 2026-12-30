//! The typed name of a block or a slot.
//!
//! Pattern: Value Object – kebab case `[a-z][a-z0-9-]{0,31}`, no `--`, no trailing `-`; a name is part of element ids and message keys.

use std::fmt;

/// Why a name is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameProblem {
    /// Empty, longer than 32 bytes or not starting with a lower-case letter.
    Shape,
    /// A character other than a lower-case letter, a digit or `-`.
    Character,
    /// `--` inside or `-` at the end.
    Hyphen,
    /// The name starts with `trusted-`: those block names are reserved for the surfaces only the compositor draws.
    Reserved,
}

/// The prefix of block names that only the trusted layer of the compositor may draw (the engine refuses them in a client tree too).
pub const TRUSTED_PREFIX: &str = "trusted-";

/// The name of a block.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockName(String);

impl BlockName {
    /// The name `text`, or the reason it is refused.
    ///
    /// # Errors
    /// A [`NameProblem`].
    pub fn parse(text: &str) -> Result<Self, NameProblem> {
        let first = text.bytes().next().ok_or(NameProblem::Shape)?;
        if text.len() > 32 || !first.is_ascii_lowercase() {
            return Err(NameProblem::Shape);
        }
        if !text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(NameProblem::Character);
        }
        if text.contains("--") || text.ends_with('-') {
            return Err(NameProblem::Hyphen);
        }
        if text.starts_with(TRUSTED_PREFIX) {
            return Err(NameProblem::Reserved);
        }
        Ok(Self(text.to_owned()))
    }

    /// The text of the name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BlockName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
