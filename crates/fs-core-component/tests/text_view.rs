//! Tests: the values of the block `text-view` and the font fallback plan.

use fs_core_component::font_fallback::{Coverage, Run, missing, runs};
use fs_core_component::text_view::{
    Document, Inline, ListItem, MOST_BLOCKS, Mark, MarkKind, TextBlock,
};
use fs_core_component::{BlockName, Catalog};

/// A fake engine: each family covers a fixed set of characters.
struct Fake(Vec<(&'static str, &'static str)>);

impl Coverage for Fake {
    fn covers(&self, family: &str, c: char) -> bool {
        self.0
            .iter()
            .any(|(f, chars)| *f == family && chars.contains(c))
    }
}

fn families(list: &[&str]) -> Vec<String> {
    list.iter().map(|f| (*f).to_owned()).collect()
}

#[test]
fn the_block_is_in_the_catalog_with_its_parts() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(fs_core_component::text_view::BLOCK).expect("name"))
        .expect("the block text-view");
    assert!(block.has_part("heading"));
    assert!(block.has_part("tick"));
}

#[test]
fn a_mark_outside_the_text_is_cut_away_and_never_drawn() {
    let text = Inline {
        text: "abcd".into(),
        marks: vec![
            Mark {
                kind: MarkKind::Strong,
                start: 0,
                end: 2,
            },
            Mark {
                kind: MarkKind::Emphasis,
                start: 3,
                end: 9,
            },
            Mark {
                kind: MarkKind::Strike,
                start: 2,
                end: 2,
            },
        ],
    };
    let kept: Vec<_> = text.valid_marks().collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].kind, MarkKind::Strong);
}

#[test]
fn the_plain_text_of_a_document_walks_lists_quotes_and_tables() {
    let list = TextBlock::List {
        ordered: false,
        start: 1,
        items: vec![
            ListItem {
                task: Some(true),
                blocks: vec![TextBlock::Paragraph(Inline::plain("one"))],
            },
            ListItem {
                task: None,
                blocks: vec![TextBlock::Paragraph(Inline::plain("two"))],
            },
        ],
    };
    assert_eq!(list.plain_text(), "one\ntwo");
    let table = TextBlock::Table {
        align: vec![],
        rows: vec![
            vec![Inline::plain("a"), Inline::plain("b")],
            vec![Inline::plain("c"), Inline::plain("d")],
        ],
    };
    assert_eq!(table.plain_text(), "a\tb\nc\td");
    assert_eq!(TextBlock::Quote(vec![list]).plain_text(), "one\ntwo");
    assert_eq!(TextBlock::Rule.plain_text(), "");
}

#[test]
fn a_long_document_says_how_many_blocks_are_not_drawn() {
    let doc = Document {
        title: String::new(),
        blocks: (0..MOST_BLOCKS + 7).map(|_| TextBlock::Rule).collect(),
    };
    let (drawn, left_out) = doc.drawn();
    assert_eq!(drawn.len(), MOST_BLOCKS);
    assert_eq!(left_out, 7);
}

#[test]
fn a_text_of_two_families_breaks_only_where_a_letter_changes_family() {
    let fake = Fake(vec![("main", "abc "), ("indic", "\u{0915}\u{0916}")]);
    let list = families(&["main", "indic"]);
    let got = runs("ab \u{0915}\u{0916} c", &list, &fake);
    assert_eq!(
        got,
        [
            Run {
                text: "ab ".into(),
                family: Some("main".into())
            },
            Run {
                text: "\u{0915}\u{0916} ".into(),
                family: Some("indic".into())
            },
            Run {
                text: "c".into(),
                family: Some("main".into())
            },
        ]
    );
}

#[test]
fn a_character_no_family_has_is_a_run_without_family_and_is_counted() {
    let fake = Fake(vec![("main", "ab")]);
    let list = families(&["main"]);
    let got = runs("a?b", &list, &fake);
    assert_eq!(got.len(), 3);
    assert_eq!(
        got[1],
        Run {
            text: "?".into(),
            family: None
        }
    );
    assert_eq!(missing("a?b ?", &list, &fake), 2);
}

#[test]
fn the_order_of_the_list_decides_and_an_empty_list_has_no_family() {
    let fake = Fake(vec![("one", "x"), ("two", "x")]);
    assert_eq!(
        runs("x", &families(&["two", "one"]), &fake)[0]
            .family
            .as_deref(),
        Some("two")
    );
    assert_eq!(runs("x", &[], &fake)[0].family, None);
    assert!(runs("", &families(&["one"]), &fake).is_empty());
}
