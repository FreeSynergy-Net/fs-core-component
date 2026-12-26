//! The values of the block `grid`: rows and columns the person moves through with keys, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding). A row has a key (a node id of the scene, never a
//! record id) and the words of its cells; the marks `selected` and `current` are two flags. As in the table, a short row is filled with
//! empty cells and a long row is cut at the columns.

/// The name of the block.
pub const BLOCK: &str = "grid";

/// The most columns the block draws (data of the block).
pub const MOST_COLUMNS: usize = 24;

/// One row of the grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridRow {
    /// The key of the row: what an event of the person names (the id of the row node), never a record id.
    pub key: String,
    /// The words of the cells, in order.
    pub cells: Vec<String>,
    /// The row is part of the choice.
    pub selected: bool,
    /// The row is under the keyboard.
    pub current: bool,
}

/// What a grid shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    /// The words of the column heads, in order.
    pub columns: Vec<String>,
    /// The rows, in order.
    pub rows: Vec<GridRow>,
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
            columns: vec!["Name".into(), "Version".into()],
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
        }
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
}
