//! The chart as a whole: rows, bars and links, and the check of the values the drawer relies on.
//!
//! Pattern: Value Object with one pure check (no state, no handler).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{BTreeMap, BTreeSet};

use crate::gantt::{FULL, GanttBar, GanttLink, GanttProblem, GanttRow, GanttState};

/// What the chart shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gantt {
    /// The rows, top first.
    pub rows: Vec<GanttRow>,
    /// The bars.
    pub bars: Vec<GanttBar>,
    /// The dependency arrows.
    pub links: Vec<GanttLink>,
}

impl Gantt {
    /// The state that replaces the chart, if there is one: no bar is `Empty`.
    pub fn state(&self) -> Option<GanttState> {
        self.bars.is_empty().then_some(GanttState::Empty)
    }

    /// Everything wrong with the values, in the order rows, bars, links; empty when the chart can be drawn as it is.
    pub fn problems(&self) -> Vec<GanttProblem> {
        let mut out = Vec::new();
        let mut rows = BTreeSet::new();
        for row in &self.rows {
            if !rows.insert(row.id.as_str()) {
                out.push(GanttProblem::DuplicateId(row.id.clone()));
            }
        }
        let mut bars = BTreeSet::new();
        for bar in &self.bars {
            if !bars.insert(bar.id.as_str()) {
                out.push(GanttProblem::DuplicateId(bar.id.clone()));
            }
            if bar.end < bar.start {
                out.push(GanttProblem::EndBeforeStart(bar.id.clone()));
            }
            if bar.progress.is_some_and(|p| p > FULL) {
                out.push(GanttProblem::ProgressAbove100(bar.id.clone()));
            }
            if !rows.contains(bar.row.as_str()) {
                out.push(GanttProblem::UnknownRow(bar.id.clone()));
            }
        }
        for link in &self.links {
            for end in [&link.from, &link.to] {
                if !bars.contains(end.as_str()) {
                    out.push(GanttProblem::UnknownBar(end.clone()));
                }
            }
        }
        out.extend(self.cycles());
        out
    }

    /// The self links and the bars where a cycle of links closes, each reported once, in the order of the bars.
    fn cycles(&self) -> Vec<GanttProblem> {
        let mut next: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut out = Vec::new();
        for link in &self.links {
            if link.from == link.to {
                out.push(GanttProblem::SelfLink(link.from.clone()));
            } else {
                next.entry(link.from.as_str())
                    .or_default()
                    .push(link.to.as_str());
            }
        }
        let mut done = BTreeSet::new();
        let mut closing = BTreeSet::new();
        let mut on_path = BTreeSet::new();
        for bar in &self.bars {
            walk(
                bar.id.as_str(),
                &next,
                &mut on_path,
                &mut done,
                &mut closing,
            );
        }
        for bar in &self.bars {
            if closing.contains(bar.id.as_str()) {
                out.push(GanttProblem::LinkCycle(bar.id.clone()));
            }
        }
        out
    }
}

/// Depth first from `start` with an explicit stack (a long chain of links must not use the call stack) and the bars on the path in a set
/// (no linear search); a bar met again on the path closes a cycle.
fn walk<'a>(
    start: &'a str,
    next: &BTreeMap<&'a str, Vec<&'a str>>,
    on_path: &mut BTreeSet<&'a str>,
    done: &mut BTreeSet<&'a str>,
    closing: &mut BTreeSet<&'a str>,
) {
    if !done.insert(start) {
        return;
    }
    on_path.insert(start);
    let mut stack: Vec<(&'a str, usize)> = vec![(start, 0)];
    while let Some(top) = stack.last_mut() {
        let (at, index) = *top;
        match next.get(at).and_then(|to| to.get(index)).copied() {
            None => {
                on_path.remove(at);
                stack.pop();
            }
            Some(to) => {
                top.1 += 1;
                if on_path.contains(to) {
                    closing.insert(to);
                } else if done.insert(to) {
                    on_path.insert(to);
                    stack.push((to, 0));
                }
            }
        }
    }
}
