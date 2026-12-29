//! The values of the block `text`: a run of text with its type style.
//!
//! Pattern: Value Object – a displayed text and a closed style word; the drawer of an engine picks the face and the colour.

/// The name of the block.
pub const BLOCK: &str = "text";

/// The type styles of a run (the variants of the block).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextStyle {
    /// Plain running text.
    #[default]
    Plain,
    /// Capitals.
    Caps,
    /// Capitals, dimmed.
    CapsDim,
    /// Fixed width.
    Mono,
    /// Smaller.
    Sub,
    /// Dimmed.
    Quiet,
    /// Tone: all well.
    Ok,
    /// Tone: take care.
    Warning,
    /// Tone: for your information.
    Info,
    /// Tone: failed.
    Error,
    /// A title.
    Title,
    /// Strong.
    Strong,
}

impl TextStyle {
    /// Every style, in order.
    pub const ALL: [Self; 12] = [
        Self::Plain,
        Self::Caps,
        Self::CapsDim,
        Self::Mono,
        Self::Sub,
        Self::Quiet,
        Self::Ok,
        Self::Warning,
        Self::Info,
        Self::Error,
        Self::Title,
        Self::Strong,
    ];

    /// The variant name in the contract file; `None` for plain text (no variant).
    pub const fn variant(self) -> Option<&'static str> {
        match self {
            Self::Plain => None,
            Self::Caps => Some("caps"),
            Self::CapsDim => Some("caps-dim"),
            Self::Mono => Some("mono"),
            Self::Sub => Some("sub"),
            Self::Quiet => Some("quiet"),
            Self::Ok => Some("ok"),
            Self::Warning => Some("warning"),
            Self::Info => Some("info"),
            Self::Error => Some("error"),
            Self::Title => Some("title"),
            Self::Strong => Some("strong"),
        }
    }
}

/// What the block shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    /// The displayed text.
    pub text: String,
    /// The type style.
    pub style: TextStyle,
}
