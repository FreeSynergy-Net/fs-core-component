//! `fs-core-components`: the primitives of layout and size that every renderer of FreeSynergy shares, as pure functions over plain
//! values. One module per primitive: [`fit`] (the sizes of a panel, merged from contract, theme, layout and person) and [`flow`] (panels
//! in reading order shrink to their smallest width before they wrap). Nothing here draws, reads a file or knows a toolkit; a renderer
//! asks these functions and draws what they answer.
//!
//! This crate lives inside the repository `fs-core-component` until the repository `fs-core-components` exists; then the folder moves,
//! the crate name stays (no rename of code or pins).
//!
//! Pattern: none — this file only declares modules.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

pub mod fit;
pub mod flow;
