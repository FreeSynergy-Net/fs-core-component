//! Rows of the steps: `move_by` over the columns a person sees, and `best_fit` inside the bounds of a column.
//!
//! Pattern: Table of cases – each row names one rule of the steps and proves it on the small grid of the parent rows.

use super::{grid, labels};
use crate::grid_layout::*;

#[test]
fn a_column_moves_by_steps_and_stops_at_both_ends() {
    let g = grid();
    let once = GridLayout::default().move_by(&g, "size", -1);
    assert_eq!(
        labels(&once.apply(&g)),
        ["Name", "Version", "Size", "Notes"]
    );
    let far = GridLayout::default().move_by(&g, "size", -99);
    assert_eq!(labels(&far.apply(&g)), ["Size", "Name", "Version", "Notes"]);
    let end = GridLayout::default().move_by(&g, "name", 99);
    assert_eq!(labels(&end.apply(&g)), ["Version", "Notes", "Size", "Name"]);
    let none = GridLayout::default().move_by(&g, "nope", 1);
    assert_eq!(
        labels(&none.apply(&g)),
        ["Name", "Version", "Notes", "Size"]
    );
}

#[test]
fn best_fit_sets_the_measured_width_inside_the_bounds_of_the_column() {
    let mut g = grid();
    g.columns[1].max_width = Some(120);
    let width = |layout: &GridLayout, at: usize| layout.apply(&g).columns[at].width;
    let fit = GridLayout::default().best_fit(&g, "name", 200);
    assert_eq!(width(&fit, 0), ColumnWidth::Fixed(200));
    assert_eq!(
        width(&GridLayout::default().best_fit(&g, "version", 500), 1),
        ColumnWidth::Fixed(120)
    );
    assert_eq!(
        width(&GridLayout::default().best_fit(&g, "name", 3), 0),
        ColumnWidth::Fixed(40)
    );
    assert_eq!(GridLayout::default().best_fit(&g, "nope", 90).apply(&g), g);
}

#[test]
fn a_step_over_a_hidden_column_still_shows_a_change() {
    let g = grid();
    let hidden = GridLayout::default().hide(&g, "version");
    let left = hidden.move_by(&g, "notes", -1);
    assert_eq!(labels(&left.apply(&g)), ["Notes", "Name", "Size"]);
    let right = hidden.move_by(&g, "name", 1);
    assert_eq!(labels(&right.apply(&g)), ["Notes", "Name", "Size"]);
    let shown = right.show(&g, "version");
    assert_eq!(
        labels(&shown.apply(&g)),
        ["Version", "Notes", "Name", "Size"]
    );
}
