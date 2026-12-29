//! The values of the block `table`: static rows and columns for reading, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding); the drawer of an engine turns them into pixels. A row
//! carries the displayed words of its cells, one per column; a row with fewer cells than the table has columns shows the rest empty, a row
//! with more shows only as many as there are columns (the drawer never invents a column).

/// The name of the block.
pub const BLOCK: &str = "table";

/// The most columns the block draws (data of the block; a table of more is cut here, never wrapped).
pub const MOST_COLUMNS: usize = 24;

/// What a table shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// The caption, when there is one.
    pub caption: Option<String>,
    /// The words of the column heads, in order.
    pub columns: Vec<String>,
    /// The rows, in order.
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// The number of columns drawn.
    pub fn width(&self) -> usize {
        self.columns.len().min(MOST_COLUMNS)
    }

    /// The cells of row `at` as drawn: exactly [`Table::width`] words, missing cells empty, extra cells dropped.
    pub fn cells(&self, at: usize) -> Vec<String> {
        let row = self.rows.get(at).map_or(&[][..], Vec::as_slice);
        (0..self.width())
            .map(|c| row.get(c).cloned().unwrap_or_default())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(columns: &[&str], rows: &[&[&str]]) -> Table {
        Table {
            caption: None,
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
                .collect(),
        }
    }

    #[test]
    fn a_short_row_is_filled_with_empty_cells_and_a_long_row_is_cut_at_the_columns() {
        let t = table(
            &["Name", "Version"],
            &[&["fs-a"], &["fs-b", "0.1.0", "extra"]],
        );
        assert_eq!(t.cells(0), ["fs-a", ""]);
        assert_eq!(t.cells(1), ["fs-b", "0.1.0"]);
    }

    #[test]
    fn a_row_that_does_not_exist_is_all_empty() {
        let t = table(&["A", "B"], &[]);
        assert_eq!(t.cells(5), ["", ""]);
    }

    #[test]
    fn more_columns_than_the_most_are_cut() {
        let names: Vec<String> = (0..MOST_COLUMNS + 3).map(|i| i.to_string()).collect();
        let t = Table {
            caption: None,
            columns: names,
            rows: vec![],
        };
        assert_eq!(t.width(), MOST_COLUMNS);
    }
}
