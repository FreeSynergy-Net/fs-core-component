//! One block: what it takes and what it shows.
//!
//! Pattern: Value Object (read from the contract file, never built by a drawer).

use serde::Deserialize;

/// What a slot takes. A closed set: a contract file with another word is refused when it is read, and a new kind breaks every
/// consumer at compile time (the enum is not `non_exhaustive` on purpose).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SlotKind {
    /// Records (rows, cards).
    Records,
    /// One displayed value.
    Value,
    /// A command the page may call.
    Command,
    /// A grouping of the records (columns, lanes).
    Grouping,
}

/// One slot of a block: a named place a value, records or a command are bound to.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Slot {
    /// The slot name.
    pub slot: String,
    /// What it takes.
    pub kind: SlotKind,
    /// How many bindings it takes at most (commands), when said.
    #[serde(default)]
    pub repeat: Option<u32>,
    /// The block cannot be drawn without it.
    #[serde(default)]
    pub required: bool,
}

/// One block of the contract.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Block {
    /// A line saying what the block is.
    #[serde(default)]
    pub summary: String,
    /// The slots it takes.
    #[serde(default)]
    pub accepts: Vec<Slot>,
    /// The parts a drawer must name.
    #[serde(default)]
    pub parts: Vec<String>,
    /// The states it shows.
    #[serde(default)]
    pub states: Vec<String>,
    /// The variants it knows.
    #[serde(default)]
    pub variants: Vec<String>,
    /// What it tells the page on its own (`choice`).
    #[serde(default)]
    pub reports: Vec<String>,
}

impl Block {
    /// The slot named `name`.
    pub fn slot(&self, name: &str) -> Option<&Slot> {
        self.accepts.iter().find(|s| s.slot == name)
    }

    /// The slots a binding must not leave out.
    pub fn required(&self) -> impl Iterator<Item = &Slot> {
        self.accepts.iter().filter(|s| s.required)
    }

    /// Does the block show this state?
    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|s| s == state)
    }

    /// Does the block name this part?
    pub fn has_part(&self, part: &str) -> bool {
        self.parts.iter().any(|p| p == part)
    }
}
