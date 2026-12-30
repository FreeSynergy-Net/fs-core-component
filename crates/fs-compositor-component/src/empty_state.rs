//! The values of the block `empty-state`: what a list or page shows when there is nothing.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record); the drawer of an engine turns them into pixels.

/// The name of the block.
pub const BLOCK: &str = "empty-state";

/// The most actions the block draws (the slot `activate` takes four).
pub const MOST_ACTIONS: usize = 4;

/// What the block shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmptyState {
    /// The name of the icon (an icon name of the host, never a file), when there is one.
    pub icon: Option<String>,
    /// The title.
    pub title: String,
    /// The explaining text, when there is one.
    pub text: Option<String>,
    /// The labels of the actions, the main one first.
    pub actions: Vec<String>,
}
