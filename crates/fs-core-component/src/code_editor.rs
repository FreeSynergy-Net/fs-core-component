//! The values of the block `code-editor`: a text to edit as code, with its language, the cursor, the selection and the marks of its problems.
//!
//! Pattern: Value Object – plain values (no handler, no widget, no toolkit). The text is the whole text, lines split by `\n`. A position is a
//! line and a column counted in characters from 0, the way every editor counts. The language is a KEY (`rust`, `json`, `toml` ...): a language
//! can be added without a new release of this crate, so the set is data of the engine that colours it; a key the engine does not know is
//! drawn as plain text. A mark is a span on one line with a severity and the words that say what is wrong; the words arrive resolved (never a
//! key of a text). The editor holds a live state in the engine (cursor blink, scroll, undo); this value is what the scene says it shows NOW.

/// The name of the block.
pub const BLOCK: &str = "code-editor";

/// The most bytes of text the editor shows (data of the block; a longer text is cut at a character and the editor says how much is not shown).
pub const MOST_TEXT_BYTES: usize = 4 * 1024 * 1024;

/// The most characters of the words of one mark (a longer one is cut).
pub const MOST_WORDS_CHARS: usize = 500;

/// The most marks the editor shows (data of the block; the first ones in line order are drawn, the rest are counted in the hint line).
pub const MOST_MARKS: usize = 500;

/// A place in the text: a line and a column, both counted from 0, the column in characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    /// The line, from 0.
    pub line: usize,
    /// The column in characters, from 0.
    pub column: usize,
}

/// How serious a mark is; the most serious on a line shows its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Severity {
    /// A hint.
    Hint,
    /// For your information.
    Info,
    /// Take care.
    Warning,
    /// Wrong.
    Error,
}

impl Severity {
    /// Every severity, from the mildest.
    pub const ALL: [Self; 4] = [Self::Hint, Self::Info, Self::Warning, Self::Error];

    /// The word of the severity (a class of the drawer and a name in events).
    pub const fn word(self) -> &'static str {
        match self {
            Self::Hint => "hint",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// One mark: a span on one line, how serious it is and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The line, from 0.
    pub line: usize,
    /// The first column of the span.
    pub start: usize,
    /// One past the last column; a span that ends where it starts marks one character.
    pub end: usize,
    /// How serious it is.
    pub severity: Severity,
    /// The words that say what is wrong.
    pub words: String,
}

/// What a code editor shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeEditor {
    /// The whole text.
    pub text: String,
    /// The key of the language (`rust`, `json` ...); empty is plain text.
    pub language: String,
    /// The cursor.
    pub cursor: Position,
    /// The other end of the selection, when there is one (the cursor is the first end).
    pub selection_from: Option<Position>,
    /// The marks of the problems, in any order.
    pub marks: Vec<Mark>,
    /// The line numbers are shown.
    pub line_numbers: bool,
    /// The text cannot be changed (state `disabled`).
    pub disabled: bool,
    /// The editor has the focus of the keys (state `focus`).
    pub focused: bool,
}

impl CodeEditor {
    /// The states that are on, in the order of the contract file (`invalid`, `disabled`, `focus`). `invalid` is on while a mark is an error.
    pub fn states(&self) -> Vec<&'static str> {
        let mut on = Vec::new();
        if self.marks.iter().any(|m| m.severity == Severity::Error) {
            on.push("invalid");
        }
        if self.disabled {
            on.push("disabled");
        }
        if self.focused {
            on.push("focus");
        }
        on
    }

    /// The text as drawn: at most [`MOST_TEXT_BYTES`], cut at a character.
    pub fn shown_text(&self) -> &str {
        if self.text.len() <= MOST_TEXT_BYTES {
            return &self.text;
        }
        let mut end = MOST_TEXT_BYTES;
        while !self.text.is_char_boundary(end) {
            end -= 1;
        }
        &self.text[..end]
    }

    /// How many bytes of the text are NOT shown (past [`MOST_TEXT_BYTES`]).
    pub fn hidden_text_bytes(&self) -> usize {
        self.text.len() - self.shown_text().len()
    }

    /// The lines of the shown text: split at `\n`, a `\r` before it is not part of the line (so `\r\n` and `\n` texts read the same).
    pub fn lines(&self) -> Vec<&str> {
        self.shown_text()
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect()
    }

    /// How many lines the text has (an empty text has one).
    pub fn line_count(&self) -> usize {
        self.lines().len()
    }

    /// The marks as drawn: in line order, at most [`MOST_MARKS`]; each one is moved into its line (the start and the end no further than the
    /// line is long, the end not before the start) and its words are cut at [`MOST_WORDS_CHARS`]; a mark of a line the text does not have is
    /// dropped.
    pub fn shown_marks(&self) -> Vec<Mark> {
        let lines = self.lines();
        let mut shown: Vec<Mark> = self
            .marks
            .iter()
            .filter(|m| m.line < lines.len())
            .map(|m| {
                let length = lines[m.line].chars().count();
                let start = m.start.min(length);
                Mark {
                    line: m.line,
                    start,
                    end: m.end.clamp(start, length),
                    severity: m.severity,
                    words: m.words.chars().take(MOST_WORDS_CHARS).collect(),
                }
            })
            .collect();
        shown.sort_by_key(|m| (m.line, m.start));
        shown.truncate(MOST_MARKS);
        shown
    }

    /// How many marks are NOT drawn (past [`MOST_MARKS`], or on a line the text does not have): the editor says so, a problem is never hidden
    /// silently.
    pub fn hidden_marks(&self) -> usize {
        self.marks.len() - self.shown_marks().len()
    }

    /// The cursor, moved to the nearest place the text has (a line the text has, a column no further than the line is long).
    pub fn cursor_in_text(&self) -> Position {
        self.clamp(self.cursor)
    }

    /// The other end of the selection, moved to the nearest place the text has.
    pub fn selection_in_text(&self) -> Option<Position> {
        self.selection_from.map(|at| self.clamp(at))
    }

    /// The selected text, when there is a selection of at least one character.
    pub fn selected_text(&self) -> Option<String> {
        let other = self.clamp(self.selection_from?);
        let here = self.clamp(self.cursor);
        let (from, to) = if other <= here {
            (other, here)
        } else {
            (here, other)
        };
        if from == to {
            return None;
        }
        let lines = self.lines();
        let mut out = String::new();
        for (line, text) in lines.iter().enumerate().take(to.line + 1).skip(from.line) {
            let chars: Vec<char> = text.chars().collect();
            let start = if line == from.line { from.column } else { 0 };
            let end = if line == to.line {
                to.column
            } else {
                chars.len()
            };
            out.extend(&chars[start..end]);
            if line != to.line {
                out.push('\n');
            }
        }
        Some(out)
    }

    fn clamp(&self, at: Position) -> Position {
        let lines = self.lines();
        let line = at.line.min(lines.len() - 1);
        let column = at.column.min(lines[line].chars().count());
        Position { line, column }
    }
}
