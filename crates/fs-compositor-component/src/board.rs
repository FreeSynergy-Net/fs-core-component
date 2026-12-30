//! The values of the blocks `board` and `board-card`: the kanban board of the Tasks case, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record); the drawer of an engine turns them into pixels.

/// The name of the block `board`.
pub const BOARD: &str = "board";

/// The name of the block `board-column`.
pub const COLUMN: &str = "board-column";

/// The name of the block `board-card`.
pub const CARD: &str = "board-card";

/// The most facts a card shows (the slot `card-facts` takes four).
pub const MOST_FACTS: usize = 4;

/// The number of card colours (`color-0` to `color-6`).
pub const COLOURS: u8 = 7;

/// The marks a card can carry; a card shows each mark it has. Four independent flags, one per state of the block `board-card`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardMarks {
    /// The card is under the keyboard.
    pub cursor: bool,
    /// The card is held for a move.
    pub held: bool,
    /// The card is carried by the pointer.
    pub carried: bool,
    /// The card is locked by someone.
    pub locked: bool,
}

/// What a card shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardCard {
    /// The title.
    pub title: String,
    /// The facts of the quiet line, in order; the drawer joins them.
    pub facts: Vec<String>,
    /// The colour variant, `0` to `6` (the meaning lives in the data, never in the colour alone).
    pub colour: Option<u8>,
    /// The marks.
    pub marks: CardMarks,
}

impl BoardCard {
    /// The facts the card shows: at most [`MOST_FACTS`].
    pub fn shown_facts(&self) -> &[String] {
        &self.facts[..self.facts.len().min(MOST_FACTS)]
    }

    /// The name of the colour variant (`color-3`), or `None` for no colour or a number out of range.
    pub fn colour_variant(&self) -> Option<String> {
        self.colour
            .filter(|c| *c < COLOURS)
            .map(|c| format!("color-{c}"))
    }
}

/// One column of the board with its cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardColumn {
    /// The heading of the column.
    pub heading: String,
    /// The cards, top first.
    pub cards: Vec<BoardCard>,
}

/// The states of the board as a whole, when it is not simply showing its columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardState {
    /// Waiting for the records.
    Busy,
    /// No card at all.
    Empty,
}

/// What the board shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Board {
    /// The columns, left first.
    pub columns: Vec<BoardColumn>,
    /// The notice line under the bar, when there is one.
    pub notice: Option<String>,
}

impl Board {
    /// The state of the board that replaces the columns, if there is one: no card in any column is `Empty`.
    pub fn state(&self) -> Option<BoardState> {
        self.columns
            .iter()
            .all(|c| c.cards.is_empty())
            .then_some(BoardState::Empty)
    }
}
