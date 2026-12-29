//! The blocks of the contract file.
//!
//! Pattern: Registry – found by the typed name; a drawer asks for its block here and keeps no list of names.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::{Block, BlockName, NameProblem};

/// The contract file of the first light, as text.
pub const FIRST_LIGHT: &str = include_str!("../contract/blocks.toml");

/// Why a contract file is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CatalogProblem {
    /// The text is not a valid contract file.
    Unreadable(String),
    /// A block has a name that is not a block name.
    Name(String, NameProblem),
}

impl fmt::Display for CatalogProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "the contract file does not read: {why}"),
            Self::Name(name, why) => write!(f, "the block name {name:?} is refused: {why:?}"),
        }
    }
}

impl std::error::Error for CatalogProblem {}

#[derive(Deserialize)]
struct File {
    block: BTreeMap<String, Block>,
}

/// The blocks, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    blocks: BTreeMap<BlockName, Block>,
}

impl Catalog {
    /// The blocks of a contract file.
    ///
    /// # Errors
    /// A [`CatalogProblem`]: the text does not read, or a block name is refused.
    pub fn read(text: &str) -> Result<Self, CatalogProblem> {
        let file: File =
            toml::from_str(text).map_err(|e| CatalogProblem::Unreadable(e.to_string()))?;
        let mut blocks = BTreeMap::new();
        for (name, block) in file.block {
            let key = BlockName::parse(&name).map_err(|why| CatalogProblem::Name(name, why))?;
            blocks.insert(key, block);
        }
        Ok(Self { blocks })
    }

    /// The blocks of the first light.
    ///
    /// # Panics
    /// Never for the file shipped with the crate (a test reads it).
    pub fn first_light() -> Self {
        Self::read(FIRST_LIGHT).expect("the shipped contract file reads")
    }

    /// The block named `name`.
    pub fn get(&self, name: &BlockName) -> Option<&Block> {
        self.blocks.get(name)
    }

    /// The names, in order.
    pub fn names(&self) -> impl Iterator<Item = &BlockName> {
        self.blocks.keys()
    }
}
