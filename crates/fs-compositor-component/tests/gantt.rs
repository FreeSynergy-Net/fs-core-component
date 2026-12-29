//! Tests: the block `gantt` in the contract file says what it takes, and the values check what the drawer relies on.
//!
//! Pattern: none; tests.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_compositor_component::gantt::{
    GanttBar, GanttLink, GanttProblem, GanttRow, GanttState, LinkKind, UnknownLinkKind,
};
use fs_compositor_component::{BlockName, Catalog, Gantt};

fn row(id: &str) -> GanttRow {
    GanttRow {
        id: id.into(),
        label: id.into(),
    }
}

fn bar(id: &str, row: &str, start: i64, end: i64) -> GanttBar {
    GanttBar {
        id: id.into(),
        row: row.into(),
        label: id.into(),
        start,
        end,
        progress: None,
        critical: false,
    }
}

fn link(from: &str, to: &str) -> GanttLink {
    GanttLink {
        from: from.into(),
        to: to.into(),
        kind: LinkKind::FinishToStart,
        lag_ms: None,
    }
}

#[test]
fn the_block_requires_rows_bars_and_the_texts_and_instants_of_a_bar() {
    let catalog = Catalog::first_light();
    let gantt = catalog
        .get(&BlockName::parse("gantt").expect("name"))
        .expect("gantt");
    let required: Vec<&str> = gantt.required().map(|s| s.slot.as_str()).collect();
    assert_eq!(
        required,
        [
            "rows",
            "bars",
            "row-label",
            "bar-row",
            "bar-label",
            "bar-start",
            "bar-end"
        ]
    );
    assert!(gantt.slot("links").is_some_and(|s| !s.required));
    for state in ["busy", "empty", "error"] {
        assert!(gantt.has_state(state), "{state}");
    }
    assert!(
        !gantt.has_state("critical"),
        "critical is the flag of a bar"
    );
    assert!(gantt.slot("bar-critical").is_some());
    for part in ["axis", "row", "bar", "milestone", "link", "notice"] {
        assert!(gantt.has_part(part), "{part}");
    }
}

#[test]
fn a_chart_without_a_bar_is_empty() {
    let chart = Gantt::default();
    assert_eq!(chart.state(), Some(GanttState::Empty));
    let chart = Gantt {
        rows: vec![row("a")],
        bars: vec![bar("t", "a", 0, 10)],
        links: vec![],
    };
    assert_eq!(chart.state(), None);
    assert_eq!(chart.problems(), []);
}

#[test]
fn a_bar_with_start_equal_to_end_is_a_milestone() {
    assert!(bar("m", "a", 5, 5).is_milestone());
    assert!(!bar("t", "a", 5, 6).is_milestone());
}

#[test]
fn the_values_say_what_is_wrong() {
    let mut late = bar("late", "a", 10, 5);
    late.progress = Some(120);
    let chart = Gantt {
        rows: vec![row("a"), row("a")],
        bars: vec![late, bar("lost", "missing", 0, 1), bar("lost", "a", 0, 1)],
        links: vec![link("late", "nowhere")],
    };
    assert_eq!(
        chart.problems(),
        [
            GanttProblem::DuplicateId("a".into()),
            GanttProblem::EndBeforeStart("late".into()),
            GanttProblem::ProgressAbove100("late".into()),
            GanttProblem::UnknownRow("lost".into()),
            GanttProblem::DuplicateId("lost".into()),
            GanttProblem::UnknownBar("nowhere".into()),
        ]
    );
}

#[test]
fn a_link_to_itself_and_a_cycle_are_problems() {
    let chart = Gantt {
        rows: vec![row("a")],
        bars: vec![
            bar("x", "a", 0, 1),
            bar("y", "a", 0, 1),
            bar("z", "a", 0, 1),
        ],
        links: vec![
            link("x", "x"),
            link("x", "y"),
            link("y", "z"),
            link("z", "x"),
        ],
    };
    assert_eq!(
        chart.problems(),
        [
            GanttProblem::SelfLink("x".into()),
            GanttProblem::LinkCycle("x".into()),
        ]
    );
    let chain = Gantt {
        rows: vec![row("a")],
        bars: vec![bar("x", "a", 0, 1), bar("y", "a", 0, 1)],
        links: vec![link("x", "y")],
    };
    assert_eq!(chain.problems(), []);
}

#[test]
fn a_link_kind_is_read_by_its_word_and_an_unknown_word_is_refused() {
    for word in LinkKind::WORDS {
        assert_eq!(LinkKind::read(word).expect("a kind").word(), word);
    }
    assert_eq!(
        LinkKind::read("finish-to-start"),
        Ok(LinkKind::FinishToStart)
    );
    assert_eq!(
        LinkKind::read("start-to-end"),
        Err(UnknownLinkKind("start-to-end".into()))
    );
    assert_eq!(LinkKind::read(""), Err(UnknownLinkKind(String::new())));
}

#[test]
fn a_chain_of_five_thousand_bars_is_walked_without_the_call_stack() {
    let names: Vec<String> = (0..5_000).map(|n| format!("b{n}")).collect();
    let mut chart = Gantt {
        rows: vec![row("a")],
        bars: names.iter().map(|n| bar(n, "a", 0, 1)).collect(),
        links: names.windows(2).map(|w| link(&w[0], &w[1])).collect(),
    };
    assert_eq!(chart.problems(), []);
    chart.links.push(link("b4999", "b0"));
    assert_eq!(chart.problems(), [GanttProblem::LinkCycle("b0".into())]);
}
