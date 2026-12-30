//! Tests: the contract file of the first light reads, and each of the six blocks says what it takes.

use fs_core_component::{BlockName, Catalog, CatalogProblem, NameProblem};

fn name(text: &str) -> BlockName {
    BlockName::parse(text).expect("a block name")
}

#[test]
fn the_catalog_has_exactly_the_first_light_and_the_case_blocks() {
    let catalog = Catalog::first_light();
    let names: Vec<&str> = catalog.names().map(BlockName::as_str).collect();
    assert_eq!(
        names,
        [
            "app-window",
            "board",
            "board-card",
            "board-column",
            "checklist",
            "code-editor",
            "detail-page",
            "empty-state",
            "form-field",
            "gantt",
            "grid",
            "partial-notice",
            "select",
            "split",
            "table",
            "text",
            "tile",
            "tile-grid",
            "workbench"
        ]
    );
}

#[test]
fn select_requires_its_options_and_the_label_of_an_option() {
    let catalog = Catalog::first_light();
    let select = catalog.get(&name("select")).expect("select");
    let required: Vec<&str> = select.required().map(|s| s.slot.as_str()).collect();
    assert_eq!(required, ["options", "option-label"]);
    assert!(select.has_state("open"));
    assert!(select.has_part("listbox"));
    assert_eq!(select.reports, ["choice"]);
}

#[test]
fn the_empty_state_takes_up_to_four_actions_and_the_form_field_one_record() {
    let catalog = Catalog::first_light();
    let empty = catalog.get(&name("empty-state")).expect("empty-state");
    assert_eq!(empty.slot("activate").and_then(|s| s.repeat), Some(4));
    let field = catalog.get(&name("form-field")).expect("form-field");
    assert!(field.slot("record").is_some_and(|s| s.required));
}

#[test]
fn a_block_name_has_one_rule() {
    for (bad, why) in [
        ("", NameProblem::Shape),
        ("Table", NameProblem::Shape),
        ("a_b", NameProblem::Character),
        ("a--b", NameProblem::Hyphen),
        ("a-", NameProblem::Hyphen),
        ("trusted-frame", NameProblem::Reserved),
    ] {
        assert_eq!(BlockName::parse(bad), Err(why), "{bad:?}");
    }
    assert!(BlockName::parse("detail-page").is_ok());
}

#[test]
fn a_slot_kind_is_a_closed_set_and_a_file_with_another_word_is_refused() {
    use fs_core_component::SlotKind;
    let catalog = Catalog::first_light();
    let select = catalog.get(&name("select")).expect("select");
    assert_eq!(
        select.slot("options").map(|s| s.kind),
        Some(SlotKind::Records)
    );
    let bad = "[block.x]\naccepts = [{ slot = \"a\", kind = \"shouting\" }]\n";
    assert!(matches!(
        Catalog::read(bad),
        Err(CatalogProblem::Unreadable(_))
    ));
}

#[test]
fn a_file_that_does_not_read_or_names_a_block_badly_is_refused() {
    assert!(matches!(
        Catalog::read("[block"),
        Err(CatalogProblem::Unreadable(_))
    ));
    assert!(matches!(
        Catalog::read("[block.Bad]\nsummary = \"x\"\n"),
        Err(CatalogProblem::Name(..))
    ));
}

#[test]
fn the_empty_state_values_match_its_block() {
    use fs_core_component::empty_state::{BLOCK, MOST_ACTIONS};
    let catalog = Catalog::first_light();
    let block = catalog.get(&name(BLOCK)).expect("the block");
    assert_eq!(
        block.slot("activate").and_then(|s| s.repeat),
        u32::try_from(MOST_ACTIONS).ok()
    );
}

#[test]
fn the_board_values_match_their_blocks() {
    use fs_core_component::board::{
        BOARD, Board, BoardCard, BoardColumn, BoardState, CARD, COLOURS, COLUMN, MOST_FACTS,
    };
    let catalog = Catalog::first_light();
    let board = catalog.get(&name(BOARD)).expect("board");
    assert_eq!(
        board.slot("card-facts").and_then(|s| s.repeat),
        u32::try_from(MOST_FACTS).ok()
    );
    let column = catalog.get(&name(COLUMN)).expect("board-column");
    assert!(column.has_part("heading") && column.has_part("cards"));
    let card = catalog.get(&name(CARD)).expect("board-card");
    for variant in 0..COLOURS {
        let card_value = BoardCard {
            colour: Some(variant),
            ..BoardCard::default()
        };
        let named = card_value.colour_variant().expect("a variant");
        assert!(card.variants.contains(&named), "{named}");
    }
    assert_eq!(
        BoardCard {
            colour: Some(COLOURS),
            ..BoardCard::default()
        }
        .colour_variant(),
        None
    );
    let many = BoardCard {
        facts: (0..9).map(|n| n.to_string()).collect(),
        ..BoardCard::default()
    };
    assert_eq!(many.shown_facts().len(), MOST_FACTS);
    let empty = Board {
        columns: vec![BoardColumn::default()],
        notice: None,
    };
    assert_eq!(empty.state(), Some(BoardState::Empty));
    let one = Board {
        columns: vec![BoardColumn {
            heading: "To do".into(),
            cards: vec![BoardCard::default()],
        }],
        notice: None,
    };
    assert_eq!(one.state(), None);
}

#[test]
fn every_text_style_is_a_variant_of_the_text_block() {
    use fs_core_component::text::{BLOCK, TextStyle};
    let catalog = Catalog::first_light();
    let block = catalog.get(&name(BLOCK)).expect("text");
    let named: Vec<&str> = TextStyle::ALL.iter().filter_map(|s| s.variant()).collect();
    assert_eq!(named.len(), block.variants.len());
    for v in named {
        assert!(block.variants.iter().any(|b| b == v), "{v}");
    }
}

#[test]
fn the_workbench_is_a_frame_with_a_root_and_a_divider() {
    let catalog = Catalog::first_light();
    let workbench = catalog.get(&name("workbench")).expect("workbench");
    assert!(workbench.has_part("root") && workbench.has_part("divider"));
    assert!(
        !workbench.has_part("side"),
        "the places are children, not parts"
    );
    assert!(workbench.has_state("default"));
    assert!(workbench.slot("side-width").is_some_and(|s| !s.required));
}

#[test]
fn the_split_is_a_frame_with_a_root_a_pane_and_a_divider() {
    let catalog = Catalog::first_light();
    let split = catalog.get(&name("split")).expect("split");
    assert!(split.has_part("root") && split.has_part("pane") && split.has_part("divider"));
    assert!(split.has_state("default"));
}

#[test]
fn the_tile_grid_holds_tiles_whose_face_is_a_picture_by_name() {
    let catalog = Catalog::first_light();
    let grid = catalog.get(&name("tile-grid")).expect("tile-grid");
    assert!(grid.has_part("root") && grid.has_part("scroll"));
    assert_eq!(grid.reports, ["choice"]);
    let tile = catalog.get(&name("tile")).expect("tile");
    for part in [
        "face",
        "title",
        "number",
        "facts",
        "fact-label",
        "fact-value",
    ] {
        assert!(tile.has_part(part), "{part}");
    }
    assert!(tile.has_state("selected"));
}

#[test]
fn the_code_editor_values_match_their_block() {
    use fs_core_component::code_editor::{BLOCK, CodeEditor, Mark, Position, Severity};
    let catalog = Catalog::first_light();
    let block = catalog.get(&name(BLOCK)).expect("code-editor");
    for part in ["root", "gutter", "line-number", "code", "mark", "hint"] {
        assert!(block.has_part(part), "{part}");
    }
    let editor = CodeEditor {
        text: "a\nbc\nd".into(),
        cursor: Position { line: 2, column: 1 },
        selection_from: Some(Position { line: 0, column: 0 }),
        marks: vec![
            Mark {
                line: 9,
                start: 0,
                end: 1,
                severity: Severity::Error,
                words: "gone".into(),
            },
            Mark {
                line: 1,
                start: 1,
                end: 2,
                severity: Severity::Error,
                words: "bad".into(),
            },
        ],
        focused: true,
        ..CodeEditor::default()
    };
    assert_eq!(editor.states(), ["invalid", "focus"]);
    assert_eq!(editor.shown_marks().len(), 1);
    assert_eq!(editor.hidden_marks(), 1);
    assert_eq!(editor.selected_text().as_deref(), Some("a\nbc\nd"));
    let off = CodeEditor {
        cursor: Position {
            line: 40,
            column: 40,
        },
        ..editor
    };
    assert_eq!(off.cursor_in_text(), Position { line: 2, column: 1 });
}

#[test]
fn a_mark_is_moved_into_its_line_and_its_words_are_cut() {
    use fs_core_component::code_editor::{CodeEditor, MOST_WORDS_CHARS, Mark, Severity};
    let mark = |line, start, end, words: &str| Mark {
        line,
        start,
        end,
        severity: Severity::Warning,
        words: words.into(),
    };
    let editor = CodeEditor {
        text: "abc\nde".into(),
        marks: vec![
            mark(0, 2, 99, "past the end"),
            mark(0, 9, 12, "start past the end"),
            mark(1, 2, 0, "reversed"),
            mark(0, 0, 1, &"w".repeat(MOST_WORDS_CHARS + 50)),
        ],
        ..CodeEditor::default()
    };
    let shown = editor.shown_marks();
    let spans: Vec<(usize, usize, usize)> =
        shown.iter().map(|m| (m.line, m.start, m.end)).collect();
    assert_eq!(spans, [(0, 0, 1), (0, 2, 3), (0, 3, 3), (1, 2, 2)]);
    assert!(shown.iter().all(|m| m.start <= m.end));
    assert_eq!(shown[0].words.chars().count(), MOST_WORDS_CHARS);
}

#[test]
fn a_carriage_return_before_a_line_feed_is_not_part_of_the_line() {
    use fs_core_component::code_editor::{CodeEditor, Position};
    let editor = CodeEditor {
        text: "ab\r\ncd".into(),
        cursor: Position { line: 0, column: 9 },
        ..CodeEditor::default()
    };
    assert_eq!(editor.lines(), ["ab", "cd"]);
    assert_eq!(editor.line_count(), 2);
    assert_eq!(editor.cursor_in_text(), Position { line: 0, column: 2 });
}

#[test]
fn a_text_past_the_bound_is_cut_at_a_character_and_says_how_much() {
    use fs_core_component::code_editor::{CodeEditor, MOST_TEXT_BYTES};
    let editor = CodeEditor {
        text: format!("{}é", "a".repeat(MOST_TEXT_BYTES - 1)),
        ..CodeEditor::default()
    };
    assert_eq!(editor.shown_text().len(), MOST_TEXT_BYTES - 1);
    assert_eq!(editor.hidden_text_bytes(), 2);
}

#[test]
fn a_selection_past_the_last_line_is_moved_into_the_text() {
    use fs_core_component::code_editor::{CodeEditor, Position};
    let editor = CodeEditor {
        text: "ab\ncd".into(),
        selection_from: Some(Position {
            line: 50,
            column: 50,
        }),
        ..CodeEditor::default()
    };
    assert_eq!(
        editor.selection_in_text(),
        Some(Position { line: 1, column: 2 })
    );
}
