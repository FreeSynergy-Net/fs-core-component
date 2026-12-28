//! The values of the block `checklist`: items to tick off, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record). An item has a label, a tick (done or not) and, when ticking is not
//! allowed now, the reason why (a tick that cannot be set is shown DISABLED with its reason, never hidden).

/// The name of the block.
pub const BLOCK: &str = "checklist";

/// The most items the block draws (data of the block).
pub const MOST_ITEMS: usize = 200;

/// One item of the checklist.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChecklistItem {
    /// The words of the item.
    pub label: String,
    /// The item is done.
    pub done: bool,
    /// The tick cannot be set now.
    pub disabled: bool,
    /// Why the tick cannot be set (shown under the label), when it is disabled and the reason is known.
    pub reason: Option<String>,
}

impl ChecklistItem {
    /// An item whose tick cannot be set now: the reason is REQUIRED (a disabled tick is never shown without why); `None` for an empty reason.
    pub fn disabled(label: &str, done: bool, reason: &str) -> Option<Self> {
        (!reason.is_empty()).then(|| Self {
            label: label.to_owned(),
            done,
            disabled: true,
            reason: Some(reason.to_owned()),
        })
    }
}

/// What a checklist shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checklist {
    /// The items, in order.
    pub items: Vec<ChecklistItem>,
}

impl Checklist {
    /// The items as drawn: at most [`MOST_ITEMS`].
    pub fn shown(&self) -> &[ChecklistItem] {
        &self.items[..self.items.len().min(MOST_ITEMS)]
    }

    /// How many items are NOT drawn (the list says so: the part `more` of the block).
    pub fn hidden(&self) -> usize {
        self.items.len().saturating_sub(MOST_ITEMS)
    }

    /// How many items are done (of all the items).
    pub fn done_count(&self) -> usize {
        self.items.iter().filter(|i| i.done).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disabled_item_needs_its_reason() {
        assert!(ChecklistItem::disabled("End", false, "").is_none());
        let item = ChecklistItem::disabled("End", false, "needs the end word").expect("an item");
        assert!(item.disabled && item.reason.is_some());
    }

    #[test]
    fn the_done_count_counts_all_items_and_the_drawn_ones_are_bounded() {
        let list = Checklist {
            items: (0..250)
                .map(|n| ChecklistItem {
                    label: n.to_string(),
                    done: n % 2 == 0,
                    ..ChecklistItem::default()
                })
                .collect(),
        };
        assert_eq!(list.done_count(), 125);
        assert_eq!(list.shown().len(), MOST_ITEMS);
        assert_eq!(list.hidden(), 50);
    }
}
