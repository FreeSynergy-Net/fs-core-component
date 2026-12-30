//! The menu of a column head: the fields of the kind as check entries (shown or hidden), a divider, then the sort direction.
//!
//! Pattern: Builder – a pure walk over the fields and the grid the person sees makes the ordered entries; the compositor binds a command to each.

use crate::grid::{Grid, MOST_COLUMNS, SortOrder};
use crate::grid_field::GridField;

/// The most entries of a head menu: every field, the divider and the two directions.
pub const MOST_HEAD_MENU: usize = 32;

/// The words of the two sort entries. The caller resolves them from its text objects, so they are translatable; this crate holds no text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeadMenuWords {
    /// The entry that sorts ascending.
    pub ascending: String,
    /// The entry that sorts descending.
    pub descending: String,
}

/// One entry of the menu of a head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadMenuEntry {
    /// A field as a check entry: `checked` = the column is drawn now; pressing it shows or hides the column.
    Check {
        /// The field id (the column id of a layout).
        id: String,
        /// The words of the field.
        label: String,
        /// The column is drawn now.
        checked: bool,
    },
    /// A line between the fields and the sort entries.
    Divider,
    /// A sort direction; `selected` = the list is sorted so by this column now.
    Sort {
        /// The direction.
        order: SortOrder,
        /// The words of the entry.
        label: String,
        /// This is the order now.
        selected: bool,
    },
}

/// The entries of the head menu of a column: one check entry per field (in the order of the fields, at most [`MOST_COLUMNS`]), and, when the column
/// is sortable, a divider and the two directions. `shown` is the grid the person sees now (hidden columns already gone), `current` the order the list
/// is sorted by this column now.
pub fn head_menu(
    fields: &[GridField],
    shown: &Grid,
    sortable: bool,
    current: Option<SortOrder>,
    words: &HeadMenuWords,
) -> Vec<HeadMenuEntry> {
    let mut out: Vec<HeadMenuEntry> = fields
        .iter()
        .filter(|f| f.column().is_some())
        .take(MOST_COLUMNS)
        .map(|f| HeadMenuEntry::Check {
            id: f.id.clone(),
            label: f.label.clone(),
            checked: shown
                .columns
                .iter()
                .any(|c| c.layout_id() == Some(f.id.as_str())),
        })
        .collect();
    if sortable {
        out.push(HeadMenuEntry::Divider);
        for (order, label) in [
            (SortOrder::Ascending, &words.ascending),
            (SortOrder::Descending, &words.descending),
        ] {
            out.push(HeadMenuEntry::Sort {
                order,
                label: label.clone(),
                selected: current == Some(order),
            });
        }
    }
    out.truncate(MOST_HEAD_MENU);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::GridColumn;

    fn field(id: &str, label: &str) -> GridField {
        GridField {
            id: id.into(),
            label: label.into(),
            sortable: true,
        }
    }

    fn shown(ids: &[&str]) -> Grid {
        Grid {
            columns: ids
                .iter()
                .map(|id| GridColumn {
                    id: Some((*id).into()),
                    ..GridColumn::new(*id)
                })
                .collect(),
            ..Grid::default()
        }
    }

    fn words() -> HeadMenuWords {
        HeadMenuWords {
            ascending: "Ascending".into(),
            descending: "Descending".into(),
        }
    }

    #[test]
    fn fields_are_checks_then_a_divider_then_the_two_directions() {
        let fields = [field("name", "Name"), field("city", "City")];
        let got = head_menu(
            &fields,
            &shown(&["name"]),
            true,
            Some(SortOrder::Descending),
            &words(),
        );
        assert_eq!(got.len(), 5);
        assert_eq!(
            got[0],
            HeadMenuEntry::Check {
                id: "name".into(),
                label: "Name".into(),
                checked: true
            }
        );
        assert_eq!(
            got[1],
            HeadMenuEntry::Check {
                id: "city".into(),
                label: "City".into(),
                checked: false
            }
        );
        assert_eq!(got[2], HeadMenuEntry::Divider);
        assert_eq!(
            got[3],
            HeadMenuEntry::Sort {
                order: SortOrder::Ascending,
                label: "Ascending".into(),
                selected: false
            }
        );
        assert_eq!(
            got[4],
            HeadMenuEntry::Sort {
                order: SortOrder::Descending,
                label: "Descending".into(),
                selected: true
            }
        );
    }

    #[test]
    fn a_column_that_cannot_sort_has_no_divider_and_no_directions() {
        let got = head_menu(
            &[field("name", "Name")],
            &shown(&["name"]),
            false,
            None,
            &words(),
        );
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn fields_without_a_checked_id_are_left_out_and_the_menu_has_a_bound() {
        let mut fields = vec![field("Bad Id", "x")];
        let names: Vec<String> = (0..40).map(|i| format!("f{i}")).collect();
        fields.extend(names.iter().map(|n| field(n, n)));
        let got = head_menu(&fields, &shown(&[]), true, None, &words());
        assert_eq!(got.len(), MOST_COLUMNS + 3);
        assert!(got.len() <= MOST_HEAD_MENU);
    }
}
