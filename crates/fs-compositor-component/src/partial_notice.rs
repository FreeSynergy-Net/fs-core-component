//! The values of the block `partial-notice`: a notice that some of the data is hidden or not available.
//!
//! Pattern: Value Object – one displayed text; the drawer of an engine turns it into a quiet line. The words come with the description (texts, de
//! and en), never from the drawer.

/// The name of the block.
pub const BLOCK: &str = "partial-notice";

/// What the notice shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartialNotice {
    /// The words of the notice.
    pub text: String,
}
