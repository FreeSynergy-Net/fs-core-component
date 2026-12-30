//! The layout of a grid that a person sets: which columns are hidden, in what order the others stand and how wide they are.
//!
//! Pattern: Value Object + pure functions – a layout is a list of column entries by the stable id of the column (never a position); the person's
//! actions (hide, show, move, widen) make a NEW layout, and [`GridLayout::apply`] turns a grid into the grid the person sees. A column the layout
//! does not name stays where it was, after the named ones, so a column that is new to the program is never lost. A column without an id cannot be
//! named: it is always shown, last, in the order it had. The layout is a value only; where it is stored (the person's settings, as an object) and
//! who applies it (the compositor, before the scene is built) are not decided here.

mod text;

pub use text::{LayoutProblem, TEXT_MOST};

use crate::grid::{ColumnWidth, Grid, GridColumn, GridRow};

/// The most entries a layout keeps (data of the layout; a longer list is cut here).
pub const MOST_ENTRIES: usize = 64;

/// What the person set for one column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSetting {
    /// The id of the column.
    pub id: String,
    /// The column is not shown.
    pub hidden: bool,
    /// The room the person gave it; none = what the program says.
    pub width: Option<ColumnWidth>,
}

impl ColumnSetting {
    /// An entry for this column: shown, no width set.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            hidden: false,
            width: None,
        }
    }
}

/// The layout of one grid: the entries in the order the person wants the columns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    /// The entries, in order; an id stands once (the first wins).
    pub columns: Vec<ColumnSetting>,
}

/// The least width of a column at best fit when the column names none: the default `min-width` of the contract (logical pixels).
pub const BEST_FIT_LEAST: u32 = 40;
/// The most width of a column at best fit when the column names none: the default `max-width` of the contract (logical pixels).
pub const BEST_FIT_MOST: u32 = 2000;

impl GridLayout {
    fn position(&self, id: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.id == id)
    }

    /// The layout with an entry for EVERY named column of `grid`, in the order the person sees them now (the entries of the layout first, the new
    /// columns after, as `apply` orders them); entries of columns the grid no longer has are dropped. An action changes this full layout, so one
    /// action never moves another column.
    fn full(&self, grid: &Grid) -> Self {
        let mut columns: Vec<ColumnSetting> = Vec::new();
        for entry in &self.columns {
            let known = grid
                .columns
                .iter()
                .any(|c| c.layout_id() == Some(entry.id.as_str()));
            if known && !columns.iter().any(|c| c.id == entry.id) {
                columns.push(entry.clone());
            }
        }
        for id in grid.columns.iter().filter_map(GridColumn::layout_id) {
            if !columns.iter().any(|c| c.id == id) {
                columns.push(ColumnSetting::new(id));
            }
        }
        columns.truncate(MOST_ENTRIES);
        Self { columns }
    }

    /// The full layout of `grid`, with the entry of `id` changed by `change`; a column the grid does not have changes nothing.
    fn with(&self, grid: &Grid, id: &str, change: impl FnOnce(&mut ColumnSetting)) -> Self {
        let mut out = self.full(grid);
        if let Some(at) = out.position(id) {
            change(&mut out.columns[at]);
        }
        out
    }

    /// The layout with the column `id` of `grid` hidden.
    #[must_use]
    pub fn hide(&self, grid: &Grid, id: &str) -> Self {
        self.with(grid, id, |c| c.hidden = true)
    }

    /// The layout with the column `id` of `grid` shown again.
    #[must_use]
    pub fn show(&self, grid: &Grid, id: &str) -> Self {
        self.with(grid, id, |c| c.hidden = false)
    }

    /// The layout with the column `id` of `grid` at place `to` among the columns (a place past the end is the end).
    #[must_use]
    pub fn move_to(&self, grid: &Grid, id: &str, to: usize) -> Self {
        let mut out = self.full(grid);
        if let Some(from) = out.position(id) {
            let entry = out.columns.remove(from);
            out.columns.insert(to.min(out.columns.len()), entry);
        }
        out
    }

    /// The layout with the column `id` of `grid` moved by `steps` places (negative = towards the first), as the keys `Alt+Left` and `Alt+Right` and the
    /// drop of a dragged head do. Places are counted over the columns the person SEES: a hidden column in between is stepped over, so one step always
    /// shows a change; the column stops at both ends. A hidden column itself moves over all entries.
    #[must_use]
    pub fn move_by(&self, grid: &Grid, id: &str, steps: i32) -> Self {
        let out = self.full(grid);
        let Some(from) = out.position(id) else {
            return out;
        };
        let all = out.columns[from].hidden;
        let counted: Vec<usize> = (0..out.columns.len())
            .filter(|&at| all || at == from || !out.columns[at].hidden)
            .collect();
        let at = counted.iter().position(|&p| p == from).unwrap_or(0);
        let last = i64::try_from(counted.len().saturating_sub(1)).unwrap_or(0);
        let target = (i64::try_from(at).unwrap_or(0) + i64::from(steps)).clamp(0, last);
        let place = counted[usize::try_from(target).unwrap_or(0)];
        out.move_to(grid, id, place)
    }

    /// The layout with the column `id` of `grid` at best fit: the drawer measured the widest cell of the column (`measured`, logical pixels, the head
    /// and the cell padding included) and the column gets that room as a fixed width, kept inside the bounds of the column (its `min_width` and
    /// `max_width`, else [`BEST_FIT_LEAST`] and [`BEST_FIT_MOST`], the defaults of the contract). A column the grid does not have changes nothing.
    #[must_use]
    pub fn best_fit(&self, grid: &Grid, id: &str, measured: u32) -> Self {
        let Some(column) = grid.columns.iter().find(|c| c.layout_id() == Some(id)) else {
            return self.full(grid);
        };
        let (least, most) = column.width_range(BEST_FIT_LEAST, BEST_FIT_MOST);
        let width = u16::try_from(measured.clamp(least, most)).unwrap_or(u16::MAX);
        self.widen(grid, id, ColumnWidth::Fixed(width))
    }

    /// The layout with the column `id` of `grid` given this room. A room of zero is no room: it is `Auto` (the layout text refuses a zero width).
    #[must_use]
    pub fn widen(&self, grid: &Grid, id: &str, width: ColumnWidth) -> Self {
        let width = match width {
            ColumnWidth::Fixed(0) | ColumnWidth::Share(0) => ColumnWidth::Auto,
            other => other,
        };
        self.with(grid, id, |c| c.width = Some(width))
    }

    /// The grid the person sees: hidden columns gone, the others in the order of the layout (the unnamed ones after them, as they were), the widths
    /// the person set. The cells of every row follow the columns; the rows, the window and the variants are as they were.
    #[must_use]
    pub fn apply(&self, grid: &Grid) -> Grid {
        let mut order: Vec<usize> = Vec::new();
        for entry in self.columns.iter().take(MOST_ENTRIES) {
            let found = grid
                .columns
                .iter()
                .position(|c| c.layout_id() == Some(entry.id.as_str()));
            if let Some(at) = found.filter(|at| !order.contains(at)) {
                order.push(at);
            }
        }
        let rest: Vec<usize> = (0..grid.columns.len())
            .filter(|at| !order.contains(at))
            .collect();
        order.extend(rest);
        let setting = |column: &GridColumn| {
            let id = column.layout_id()?;
            self.columns.iter().find(|c| c.id == id)
        };
        let kept: Vec<usize> = order
            .into_iter()
            .filter(|&at| !setting(&grid.columns[at]).is_some_and(|c| c.hidden))
            .collect();
        let columns = kept
            .iter()
            .map(|&at| {
                let mut column = grid.columns[at].clone();
                if let Some(width) = setting(&column).and_then(|c| c.width) {
                    column.width = width;
                }
                column
            })
            .collect();
        let rows = grid
            .rows
            .iter()
            .map(|row| GridRow {
                cells: kept
                    .iter()
                    .map(|&at| row.cells.get(at).cloned().unwrap_or_default())
                    .collect(),
                ..row.clone()
            })
            .collect();
        Grid {
            columns,
            rows,
            ..grid.clone()
        }
    }
}

#[cfg(test)]
mod tests;
