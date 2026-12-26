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
            "detail-page",
            "empty-state",
            "form-field",
            "grid",
            "select",
            "table",
            "text"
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
