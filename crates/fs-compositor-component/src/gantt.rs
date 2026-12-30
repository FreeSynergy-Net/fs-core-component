//! The values of the block `gantt`: the task chart of the Plans case, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record); the drawer of an engine turns them into pixels. Instants are
//! whole milliseconds since the epoch (UTC); the zone and the tick scale belong to the drawer. A milestone is a bar whose start is its end.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The name of the block `gantt`.
pub const BLOCK: &str = "gantt";

/// The most a progress can be (percent).
pub const FULL: u8 = 100;

/// One line of the chart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GanttRow {
    /// The name of the row (what a bar names as its row).
    pub id: String,
    /// The text of the row.
    pub label: String,
}

/// One task bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GanttBar {
    /// The name of the bar (what a link names).
    pub id: String,
    /// The row the bar stands on.
    pub row: String,
    /// The text of the bar.
    pub label: String,
    /// The start, milliseconds since the epoch.
    pub start: i64,
    /// The end, milliseconds since the epoch; not before the start.
    pub end: i64,
    /// How far the task is, 0 to 100, when known.
    pub progress: Option<u8>,
    /// The bar is on the critical path.
    pub critical: bool,
}

impl GanttBar {
    /// A milestone is a bar whose start is its end; the drawer shows a diamond.
    pub fn is_milestone(&self) -> bool {
        self.start == self.end
    }
}

/// How a dependency arrow ties two bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    /// The second starts when the first finishes.
    FinishToStart,
    /// The second finishes when the first finishes.
    FinishToFinish,
    /// The second starts when the first starts.
    StartToStart,
    /// The second finishes when the first starts.
    StartToFinish,
}

impl LinkKind {
    /// The words of the four kinds, in the order of the type.
    pub const WORDS: [&'static str; 4] = [
        "finish-to-start",
        "finish-to-finish",
        "start-to-start",
        "start-to-finish",
    ];

    /// The word of this kind.
    pub fn word(self) -> &'static str {
        match self {
            Self::FinishToStart => Self::WORDS[0],
            Self::FinishToFinish => Self::WORDS[1],
            Self::StartToStart => Self::WORDS[2],
            Self::StartToFinish => Self::WORDS[3],
        }
    }

    /// The kind a word names.
    ///
    /// # Errors
    /// [`UnknownLinkKind`] for any other text: a kind is never guessed.
    pub fn read(word: &str) -> Result<Self, UnknownLinkKind> {
        [
            Self::FinishToStart,
            Self::FinishToFinish,
            Self::StartToStart,
            Self::StartToFinish,
        ]
        .into_iter()
        .find(|kind| kind.word() == word)
        .ok_or_else(|| UnknownLinkKind(word.to_owned()))
    }
}

/// A word that names no kind of link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLinkKind(pub String);

/// One dependency arrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GanttLink {
    /// The bar the arrow leaves.
    pub from: String,
    /// The bar the arrow reaches.
    pub to: String,
    /// How the two are tied.
    pub kind: LinkKind,
    /// The delay in milliseconds, negative for an overlap, when there is one.
    pub lag_ms: Option<i64>,
}

/// The states of the chart as a whole, when it is not simply showing its bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GanttState {
    /// Waiting for the records.
    Busy,
    /// No bar at all: the chart says why.
    Empty,
    /// The values could not be read.
    Error,
}

/// What is wrong with the values; the drawer shows the chart without the faulty part and the notice says what was left out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GanttProblem {
    /// A bar ends before it starts (the bar id).
    EndBeforeStart(String),
    /// A progress is above 100 (the bar id).
    ProgressAbove100(String),
    /// A bar names a row that is not there (the bar id).
    UnknownRow(String),
    /// A link names a bar that is not there (the bar id named).
    UnknownBar(String),
    /// Two rows or two bars have the same id.
    DuplicateId(String),
    /// A link leaves and reaches the same bar (the bar id).
    SelfLink(String),
    /// A bar lies on a cycle of links (the bar id where the cycle closes).
    LinkCycle(String),
}
