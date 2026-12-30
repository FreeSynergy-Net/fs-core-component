//! The values of the block `grid`: the list view, rows and columns the person moves through with keys, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding). A column has its words, whether the head can sort,
//! the order it is sorted by now (with its rank when more than one column is) and its room (auto, fixed pixels or a share). A row has a key (a node id of the
//! scene, never a record id), the words of its cells, an optional mark and picture name, and the marks `selected` and `current` (the row
//! under the keyboard). A list that is a page of a longer one says how many rows there are and where this page starts, so the drawer can
//! show a position line. As in the table, a short row is filled with empty cells and a long row is cut at the columns.

/// The name of the block.
pub const BLOCK: &str = "grid";

/// The most columns the block draws (data of the block).
pub const MOST_COLUMNS: usize = 24;

/// The order a column is sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

impl SortOrder {
    /// The word a scene node carries for the order.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }

    /// The order named by a word of a scene node; any other word is none.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "ascending" => Some(Self::Ascending),
            "descending" => Some(Self::Descending),
            _ => None,
        }
    }
}

/// How much room a column takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnWidth {
    /// What the words of the column need (the default).
    #[default]
    Auto,
    /// Exactly this many logical pixels (a whole number, as the `side-width` of the workbench).
    Fixed(u16),
    /// A weight of the room the fixed columns leave over.
    Share(u16),
}

/// One column of the grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridColumn {
    /// What the column is called in a layout of the person (stable, a kebab word); without one the layout cannot name it and leaves it as it is.
    pub id: Option<String>,
    /// The words of the head.
    pub label: String,
    /// The head can be pressed to sort by this column (variant `sortable`).
    pub sortable: bool,
    /// The order the list is sorted by this column now, when it is.
    pub order: Option<SortOrder>,
    /// Where this column stands among the sorted columns (1 is first); shown only when more than one column is sorted.
    pub rank: Option<u8>,
    /// The room the column takes.
    pub width: ColumnWidth,
    /// The least width (logical pixels) a drag or the layout may give the column; none = the grid's default (`min-width` of the contract).
    pub min_width: Option<u32>,
    /// The most width (logical pixels) a drag or the layout may give the column; none = the grid's default (`max-width` of the contract).
    pub max_width: Option<u32>,
    /// Best fit: the drawer sizes the column to its widest cell now (the answer to a double press on the border between two heads); it is an act, not a stored width.
    pub best_fit: bool,
}

/// The longest picture name a row may carry.
pub const GLYPH_NAME_MOST: usize = 32;

impl GridRow {
    /// The picture name of the row when it is a checked name: 1 to [`GLYPH_NAME_MOST`] characters of `a-z`, `0-9` and `-`. Any other text is none, so a
    /// client string never reaches a class name of a drawer.
    pub fn glyph_name(&self) -> Option<&str> {
        let name = self.glyph.as_deref()?;
        let fine = (1..=GLYPH_NAME_MOST).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        fine.then_some(name)
    }
}

/// The longest id of a column in a layout.
pub const COLUMN_ID_MOST: usize = 32;

impl GridColumn {
    /// The id of the column when it is a checked id: 1 to [`COLUMN_ID_MOST`] characters of `a-z`, `0-9` and `-` (the id a layout text can hold). Any
    /// other id is none: the column cannot be named by a layout and is left as it is, so a client string never forges a line of a stored layout.
    pub fn layout_id(&self) -> Option<&str> {
        let id = self.id.as_deref()?;
        let fine = (1..=COLUMN_ID_MOST).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        fine.then_some(id)
    }

    /// The least and the most width (logical pixels) the column may have, the given bounds or the defaults; the minimum is never above the maximum.
    pub fn width_range(&self, default_min: u32, default_max: u32) -> (u32, u32) {
        let least = self.min_width.unwrap_or(default_min);
        (least, self.max_width.unwrap_or(default_max).max(least))
    }

    /// A plain column with these words.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
}

/// One field of the kind a grid lists that a person may show as a column (the slot `fields`). Generic: a field is an id and its words, whatever the
/// kind is (people, tasks, files); the grid knows nothing of the kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridField {
    /// The field name (stable, a kebab word: `a-z`, `0-9`, `-`, up to [`COLUMN_ID_MOST`]); it becomes the column id a layout names.
    pub id: String,
    /// The words of the head when the field is shown.
    pub label: String,
    /// The list may be sorted by this field.
    pub sortable: bool,
}

impl GridField {
    /// The column this field makes: id and words as given, plain width. None when the id is not a checked column id.
    pub fn column(&self) -> Option<GridColumn> {
        let column = GridColumn {
            id: Some(self.id.clone()),
            label: self.label.clone(),
            sortable: self.sortable,
            ..GridColumn::default()
        };
        column.layout_id().is_some().then_some(column)
    }

    /// The columns for the fields a person chose, in the order chosen. An id that is no field, a repeated id and a field without a checked id are
    /// left out; at most [`MOST_COLUMNS`] columns. The same call serves every kind of table.
    pub fn columns_for(fields: &[GridField], chosen: &[&str]) -> Vec<GridColumn> {
        let mut out: Vec<GridColumn> = Vec::new();
        for id in chosen {
            let column = fields.iter().find(|f| f.id == *id).and_then(Self::column);
            if let Some(column) = column.filter(|c| !out.iter().any(|o| o.id == c.id)) {
                out.push(column);
            }
            if out.len() == MOST_COLUMNS {
                break;
            }
        }
        out
    }
}

/// One row of the grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridRow {
    /// The key of the row: what an event of the person names (the id of the row node), never a record id.
    pub key: String,
    /// The words of the cells, in order.
    pub cells: Vec<String>,
    /// A short marking that stands out before the first cell, when there is one (its words come with the description).
    pub mark: Option<String>,
    /// The name of a picture shown before the first cell, when there is one.
    pub glyph: Option<String>,
    /// The row is part of the choice.
    pub selected: bool,
    /// The row is under the keyboard.
    pub current: bool,
}

/// What a grid shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    /// The columns, in order.
    pub columns: Vec<GridColumn>,
    /// The rows given, in order.
    pub rows: Vec<GridRow>,
    /// How many rows the whole list has, when `rows` is only a page of it.
    pub count: Option<usize>,
    /// Variant `headless`: no row of heads is drawn (the columns still name the cells).
    pub headless: bool,
    /// Variant `cells-hold`: the cells hold elements of their own (APG interactive cells); the drawer says so with a class, the keys are the engine's.
    pub cells_hold: bool,
    /// The index (from 0) in the whole list of the first row given.
    pub offset: usize,
    /// How far the cells are scrolled to the left (logical pixels); the head scrolls with them.
    pub scroll_x: u32,
    /// How far the rows are scrolled up (logical pixels).
    pub scroll_y: u32,
}

impl Grid {
    /// The number of columns drawn.
    pub fn width(&self) -> usize {
        self.columns.len().min(MOST_COLUMNS)
    }

    /// The cells of row `at` as drawn: exactly [`Grid::width`] words.
    pub fn cells(&self, at: usize) -> Vec<String> {
        let row = self.rows.get(at).map_or(&[][..], |r| r.cells.as_slice());
        (0..self.width())
            .map(|c| row.get(c).cloned().unwrap_or_default())
            .collect()
    }

    /// The number of sorted columns shown: the ranks are shown only when there is more than one.
    pub fn sorted(&self) -> usize {
        self.columns
            .iter()
            .take(self.width())
            .filter(|c| c.order.is_some())
            .count()
    }

    /// The window the rows given are of a longer list: (the number of the first row from 1, the number of the last, the count). None when the list
    /// says no count, when no row is given, or when the page starts past the end (there is nothing to number).
    pub fn window(&self) -> Option<(usize, usize, usize)> {
        let count = self.count?;
        if self.rows.is_empty() || self.offset >= count {
            return None;
        }
        let last = self.offset.saturating_add(self.rows.len()).min(count);
        Some((self.offset + 1, last, count))
    }

    /// The keys of the rows, in order.
    pub fn keys(&self) -> Vec<&str> {
        self.rows.iter().map(|r| r.key.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            columns: vec![GridColumn::new("Name"), GridColumn::new("Version")],
            rows: vec![
                GridRow {
                    key: "r1".into(),
                    cells: vec!["fs-a".into()],
                    ..GridRow::default()
                },
                GridRow {
                    key: "r2".into(),
                    cells: vec!["fs-b".into(), "0.1.0".into(), "extra".into()],
                    current: true,
                    ..GridRow::default()
                },
            ],
            ..Grid::default()
        }
    }

    #[test]
    fn a_column_without_a_width_takes_what_its_words_need() {
        assert_eq!(GridColumn::new("A").width, ColumnWidth::Auto);
    }

    #[test]
    fn short_rows_are_filled_and_long_rows_are_cut() {
        let g = grid();
        assert_eq!(g.cells(0), ["fs-a", ""]);
        assert_eq!(g.cells(1), ["fs-b", "0.1.0"]);
        assert_eq!(g.cells(9), ["", ""]);
    }

    #[test]
    fn the_keys_are_the_row_keys_in_order() {
        assert_eq!(grid().keys(), ["r1", "r2"]);
    }

    #[test]
    fn the_window_names_the_page_of_a_longer_list() {
        let mut g = grid();
        assert_eq!(g.window(), None);
        g.count = Some(12);
        g.offset = 2;
        assert_eq!(g.window(), Some((3, 4, 12)));
        // a page past the end, an empty page and an empty list have nothing to number
        g.offset = 40;
        assert_eq!(g.window(), None);
        g.offset = 0;
        g.rows.clear();
        assert_eq!(g.window(), None);
        g.count = Some(0);
        assert_eq!(g.window(), None);
    }

    #[test]
    fn only_a_checked_picture_name_is_a_name() {
        let row = |glyph: &str| GridRow {
            glyph: Some(glyph.to_owned()),
            ..GridRow::default()
        };
        assert_eq!(row("package-2").glyph_name(), Some("package-2"));
        assert_eq!(
            row(&"a".repeat(GLYPH_NAME_MOST)).glyph_name().map(str::len),
            Some(GLYPH_NAME_MOST)
        );
        for bad in [
            "",
            "a b",
            "../x",
            "Package",
            "x fs-prompt",
            "\u{e4}",
            &"a".repeat(GLYPH_NAME_MOST + 1),
        ] {
            assert_eq!(row(bad).glyph_name(), None, "{bad}");
        }
        assert_eq!(GridRow::default().glyph_name(), None);
    }

    #[test]
    fn the_sorted_columns_are_counted_and_the_order_words_round_trip() {
        let mut g = grid();
        assert_eq!(g.sorted(), 0);
        g.columns[0].order = Some(SortOrder::Descending);
        g.columns[1].order = Some(SortOrder::Ascending);
        assert_eq!(g.sorted(), 2);
        for order in [SortOrder::Ascending, SortOrder::Descending] {
            assert_eq!(SortOrder::from_word(order.word()), Some(order));
        }
        assert_eq!(SortOrder::from_word("up"), None);
    }
}

#[cfg(test)]
mod field_tests {
    use super::*;

    fn field(id: &str, label: &str) -> GridField {
        GridField {
            id: id.into(),
            label: label.into(),
            sortable: true,
        }
    }

    #[test]
    fn columns_follow_the_chosen_order_and_skip_unknown_repeated_and_bad_ids() {
        let fields = [
            field("name", "Name"),
            field("due", "Due"),
            field("Bad Id", "x"),
        ];
        let got = GridField::columns_for(&fields, &["due", "nope", "name", "due", "Bad Id"]);
        let ids: Vec<_> = got.iter().map(|c| c.id.as_deref()).collect();
        assert_eq!(ids, [Some("due"), Some("name")]);
        assert_eq!(got[0].label, "Due");
        assert!(got[0].sortable);
    }

    #[test]
    fn at_most_the_most_columns() {
        let names: Vec<String> = (0..40).map(|i| format!("f{i}")).collect();
        let fields: Vec<_> = names.iter().map(|n| field(n, n)).collect();
        let chosen: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(GridField::columns_for(&fields, &chosen).len(), MOST_COLUMNS);
    }
}
