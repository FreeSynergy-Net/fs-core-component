//! Rows of the grid layout: the actions by column id, `apply`, the order, the widths, the stored text and the bounds.
//!
//! Pattern: Table of cases – each row names one rule of the layout and proves it on a small grid.

use super::*;

fn column(id: Option<&str>, label: &str) -> GridColumn {
    GridColumn {
        id: id.map(str::to_owned),
        ..GridColumn::new(label)
    }
}

fn grid() -> Grid {
    Grid {
        columns: vec![
            column(Some("name"), "Name"),
            column(Some("version"), "Version"),
            column(Some("notes"), "Notes"),
            column(Some("size"), "Size"),
        ],
        rows: vec![GridRow {
            key: "r1".into(),
            cells: vec!["fs-a".into(), "0.1.0".into(), "n".into(), "12".into()],
            current: true,
            ..GridRow::default()
        }],
        count: Some(40),
        offset: 5,
        headless: true,
        ..Grid::default()
    }
}

fn labels(grid: &Grid) -> Vec<&str> {
    grid.columns.iter().map(|c| c.label.as_str()).collect()
}

#[test]
fn an_empty_layout_changes_nothing() {
    assert_eq!(GridLayout::default().apply(&grid()), grid());
}

#[test]
fn a_hidden_column_is_gone_with_its_cells_and_shown_again() {
    let g = grid();
    let hidden = GridLayout::default().hide(&g, "version");
    let seen = hidden.apply(&g);
    assert_eq!(labels(&seen), ["Name", "Notes", "Size"]);
    assert_eq!(seen.rows[0].cells, ["fs-a", "n", "12"]);
    assert_eq!(hidden.show(&g, "version").apply(&g), g);
}

#[test]
fn moved_columns_come_in_the_order_of_the_layout_and_the_rest_of_the_grid_is_as_it_was() {
    let g = grid();
    let layout = GridLayout::default()
        .move_to(&g, "size", 0)
        .move_to(&g, "version", 1);
    let seen = layout.apply(&g);
    assert_eq!(labels(&seen), ["Size", "Version", "Name", "Notes"]);
    assert_eq!(seen.rows[0].cells, ["12", "0.1.0", "fs-a", "n"]);
    assert_eq!(
        (seen.count, seen.offset, seen.headless),
        (Some(40), 5, true)
    );
    assert!(seen.rows[0].current);
}

#[test]
fn an_action_moves_no_other_column() {
    let g = grid();
    let seen = GridLayout::default()
        .widen(&g, "size", ColumnWidth::Fixed(80))
        .apply(&g);
    assert_eq!(labels(&seen), ["Name", "Version", "Notes", "Size"]);
    let seen = GridLayout::default().hide(&g, "name").apply(&g);
    assert_eq!(labels(&seen), ["Version", "Notes", "Size"]);
}

#[test]
fn a_place_past_the_end_is_the_end() {
    let layout = GridLayout::default().move_to(&grid(), "name", 99);
    assert_eq!(layout.columns.last().map(|c| c.id.as_str()), Some("name"));
}

#[test]
fn a_width_set_by_the_person_wins() {
    let g = grid();
    let seen = GridLayout::default()
        .widen(&g, "size", ColumnWidth::Fixed(80))
        .apply(&g);
    assert_eq!(seen.columns[3].width, ColumnWidth::Fixed(80));
    assert_eq!(seen.columns[2].width, ColumnWidth::Auto);
}

#[test]
fn an_id_the_grid_does_not_have_changes_nothing_and_a_stored_one_that_is_gone_is_dropped() {
    let g = grid();
    assert_eq!(GridLayout::default().hide(&g, "nope").apply(&g), g);
    let stored = GridLayout::parse("gone hidden\nsize\n").expect("text");
    // the stored entry of a column the grid no longer has is ignored when it is applied and dropped by the next action
    assert_eq!(
        labels(&stored.apply(&g)),
        ["Size", "Name", "Version", "Notes"]
    );
    assert!(
        stored
            .show(&g, "size")
            .columns
            .iter()
            .all(|c| c.id != "gone")
    );
}

#[test]
fn a_column_without_an_id_cannot_be_named_and_stands_last() {
    let mut g = grid();
    g.columns[1].id = None;
    let seen = GridLayout::default().move_to(&g, "size", 0).apply(&g);
    assert_eq!(labels(&seen), ["Size", "Name", "Notes", "Version"]);
}

#[test]
fn a_layout_that_names_a_column_twice_uses_the_first_entry() {
    let layout = GridLayout {
        columns: vec![
            ColumnSetting::new("size"),
            ColumnSetting::new("name"),
            ColumnSetting::new("size"),
        ],
    };
    assert_eq!(
        labels(&layout.apply(&grid())),
        ["Size", "Name", "Version", "Notes"]
    );
}

#[test]
fn a_layout_keeps_at_most_the_most_entries() {
    let g = Grid {
        columns: (0..MOST_ENTRIES + 5)
            .map(|n| column(Some(&format!("c{n}")), "C"))
            .collect(),
        ..Grid::default()
    };
    assert_eq!(
        GridLayout::default().hide(&g, "c0").columns.len(),
        MOST_ENTRIES
    );
}

#[test]
fn the_text_form_round_trips() {
    let g = grid();
    let layout = GridLayout::default()
        .move_to(&g, "size", 0)
        .hide(&g, "version")
        .widen(&g, "name", ColumnWidth::Fixed(120))
        .widen(&g, "notes", ColumnWidth::Share(2));
    let text = layout.to_text();
    assert_eq!(
        text,
        "size\nname width=120\nversion hidden\nnotes share=2\n"
    );
    assert_eq!(GridLayout::parse(&text), Ok(layout));
    assert_eq!(GridLayout::parse(""), Ok(GridLayout::default()));
}

#[test]
fn the_reader_refuses_what_it_does_not_know() {
    use LayoutProblem::{BadId, BadWord, TooLong, TooMany, Twice};
    assert_eq!(GridLayout::parse("Name"), Err(BadId));
    assert_eq!(GridLayout::parse("a b"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=-1"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=70000"), Err(BadWord));
    assert_eq!(GridLayout::parse("a\na hidden"), Err(Twice));
    let many = (0..=MOST_ENTRIES).fold(String::new(), |mut all, n| {
        all.push('c');
        all.push_str(&n.to_string());
        all.push('\n');
        all
    });
    assert_eq!(GridLayout::parse(&many), Err(TooMany));
    assert_eq!(GridLayout::parse(&"a".repeat(TEXT_MOST + 1)), Err(TooLong));
    assert_eq!(GridLayout::parse(&"a".repeat(33)), Err(BadId));
}

#[test]
fn an_unchecked_column_id_names_no_column_and_forges_no_line() {
    let mut g = grid();
    for bad in ["Version", "ver sion", "x\ny hidden", ""] {
        g.columns[1].id = Some(bad.to_owned());
        assert_eq!(g.columns[1].layout_id(), None, "{bad:?}");
        // the column is left as it is, last among the unnamed, and the text of the layout is a layout
        let layout =
            GridLayout::default()
                .hide(&g, "name")
                .widen(&g, "size", ColumnWidth::Fixed(9));
        assert_eq!(
            GridLayout::parse(&layout.to_text()),
            Ok(layout.clone()),
            "{bad:?}"
        );
        assert!(layout.columns.iter().all(|c| c.id != "y"));
        assert_eq!(labels(&layout.apply(&g)).len(), 3);
    }
    g.columns[1].id = Some("a".repeat(33));
    assert_eq!(g.columns[1].layout_id(), None);
}

#[test]
fn back_to_auto_is_kept_and_a_zero_room_is_auto() {
    let g = grid();
    let layout = GridLayout::default().widen(&g, "size", ColumnWidth::Auto);
    assert!(layout.to_text().contains("size width=auto"));
    assert_eq!(GridLayout::parse(&layout.to_text()), Ok(layout));
    let zero = GridLayout::default().widen(&g, "size", ColumnWidth::Fixed(0));
    assert_eq!(
        zero.columns
            .iter()
            .find(|c| c.id == "size")
            .and_then(|c| c.width),
        Some(ColumnWidth::Auto)
    );
    assert_eq!(GridLayout::parse(&zero.to_text()), Ok(zero));
}

#[test]
fn a_repeated_word_a_width_with_a_share_and_a_zero_are_refused() {
    for bad in [
        "a hidden hidden",
        "a width=5 width=6",
        "a width=5 share=2",
        "a share=2 width=auto",
        "a width=0",
        "a share=0",
        "a width=",
    ] {
        assert_eq!(GridLayout::parse(bad), Err(LayoutProblem::BadWord), "{bad}");
    }
    assert!(GridLayout::parse("a hidden width=auto").is_ok());
}

#[test]
fn a_layout_built_in_code_never_writes_a_raw_id() {
    let layout = GridLayout {
        columns: vec![
            ColumnSetting::new("name"),
            ColumnSetting::new("x\ny hidden"),
            ColumnSetting::new("Bad Id"),
        ],
    };
    assert_eq!(layout.to_text(), "name\n");
    let mut g = grid();
    g.columns[1].id = Some("Bad Id".to_owned());
    // a raw entry of a column with a raw id is not known to the grid: it is dropped by the next action
    let odd = GridLayout {
        columns: vec![ColumnSetting::new("Bad Id")],
    };
    assert!(
        odd.hide(&g, "name")
            .columns
            .iter()
            .all(|c| c.id != "Bad Id")
    );
}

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
        ["Notes", "Version", "Name", "Size"]
    );
}
