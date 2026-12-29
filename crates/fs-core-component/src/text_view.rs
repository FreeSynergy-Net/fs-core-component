//! The values of the block `text-view`: a document as displayed values only (headings, paragraphs, lists, quotes, code, tables, a rule).
//!
//! Pattern: Composite – a [`Document`] holds blocks, a list item and a quote hold blocks again; a run of text carries its marks as stand-off
//! ranges counted in characters, so the model has no opinion about encodings. Plain data: no handler, no link target followed, no engine. What
//! a producer cannot express becomes [`TextBlock::Plain`] (the text is shown as it is, never dropped). The words arrive resolved (the scene
//! builder turns text objects into displayed text before the scene). A link is only REPORTED to whoever drew it, with the target as written.

/// The name of the block.
pub const BLOCK: &str = "text-view";

/// The most blocks of a document the view draws (data of the block; a longer document says how many are not drawn: part `more`).
pub const MOST_BLOCKS: usize = 2000;

/// What a mark does to the characters it covers.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkKind {
    /// Emphasis (usually italic).
    Emphasis,
    /// Strong emphasis (usually bold).
    Strong,
    /// Strike-through.
    Strike,
    /// A code span (fixed width).
    Code,
    /// A link; `href` is exactly as written, what it means is decided by whoever follows it.
    Link {
        /// The target as written.
        href: String,
    },
}

/// A mark over a range of characters: `start..end`, the end excluded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// What it does.
    pub kind: MarkKind,
    /// The first character.
    pub start: usize,
    /// One past the last character.
    pub end: usize,
}

/// A run of text with marks; marks may overlap and nest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inline {
    /// The characters.
    pub text: String,
    /// The marks over them.
    pub marks: Vec<Mark>,
}

impl Inline {
    /// Text without marks.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            marks: Vec::new(),
        }
    }

    /// The marks that lie fully inside the text (a mark that is empty or reaches past the text is cut away by the view, never drawn wrongly).
    pub fn valid_marks(&self) -> impl Iterator<Item = &Mark> {
        let len = self.text.chars().count();
        self.marks
            .iter()
            .filter(move |m| m.start < m.end && m.end <= len)
    }
}

/// The alignment of a table column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Not named (the start side).
    #[default]
    Start,
    /// Centred.
    Center,
    /// The end side.
    End,
}

/// One item of a list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    /// `Some(done)` for an item that is a task.
    pub task: Option<bool>,
    /// The content.
    pub blocks: Vec<TextBlock>,
}

/// One block of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextBlock {
    /// A heading of level 1 to 6.
    Heading {
        /// 1 to 6; the view takes any other number as the nearest level.
        level: u8,
        /// The words.
        text: Inline,
    },
    /// A paragraph.
    Paragraph(Inline),
    /// A list.
    List {
        /// Numbered.
        ordered: bool,
        /// The number of the first item of a numbered list.
        start: u64,
        /// The items.
        items: Vec<ListItem>,
    },
    /// A quotation.
    Quote(Vec<TextBlock>),
    /// Code, one string with line breaks.
    Code {
        /// A hint of the language (may be empty).
        lang: String,
        /// The code.
        text: String,
    },
    /// A table; the first row is the header.
    Table {
        /// The alignment of each column.
        align: Vec<Align>,
        /// The rows of cells.
        rows: Vec<Vec<Inline>>,
    },
    /// A horizontal rule.
    Rule,
    /// Text that could not be mapped to anything else; shown as it is.
    Plain(String),
}

/// A document: a title and its blocks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    /// The title to show (may be empty).
    pub title: String,
    /// The blocks, in order.
    pub blocks: Vec<TextBlock>,
}

impl Document {
    /// The blocks the view draws and how many it leaves out (past [`MOST_BLOCKS`]).
    pub fn drawn(&self) -> (&[TextBlock], usize) {
        let drawn = self.blocks.len().min(MOST_BLOCKS);
        (&self.blocks[..drawn], self.blocks.len() - drawn)
    }
}

impl TextBlock {
    /// The text of the block without any formatting; blocks of a list or a quote are joined by line breaks, the cells of a row by a tab.
    pub fn plain_text(&self) -> String {
        match self {
            Self::Heading { text, .. } | Self::Paragraph(text) => text.text.clone(),
            Self::List { items, .. } => join(items.iter().flat_map(|i| i.blocks.iter())),
            Self::Quote(blocks) => join(blocks.iter()),
            Self::Code { text, .. } | Self::Plain(text) => text.clone(),
            Self::Table { rows, .. } => rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|c| c.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\t")
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Rule => String::new(),
        }
    }
}

fn join<'a>(blocks: impl Iterator<Item = &'a TextBlock>) -> String {
    blocks
        .map(TextBlock::plain_text)
        .collect::<Vec<_>>()
        .join("\n")
}
