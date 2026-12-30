//! The fields of a kind a grid may show as columns (the slot `fields`).
//!
//! Pattern: Value object with a pure builder – the field is plain data; `columns_for` makes the columns from it and holds no state.

use crate::grid::{GridColumn, MOST_COLUMNS};

/// One field of the kind a grid lists that a person may show as a column (the slot `fields`). Generic: a field is an id and its words, whatever the
/// kind is (people, tasks, files); the grid knows nothing of the kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridField {
    /// The field name (stable, a kebab word: `a-z`, `0-9`, `-`, up to [`crate::grid::COLUMN_ID_MOST`]); it becomes the column id a layout names.
    pub id: String,
    /// The words of the head when the field is shown.
    pub label: String,
    /// The list may be sorted by this field.
    pub sortable: bool,
}

impl GridField {
    /// The column this field makes: id and words as given, plain width. None when the id is not a checked column id.
    pub fn column(&self) -> Option<GridColumn> {
        let column = GridColumn {
            id: Some(self.id.clone()),
            label: self.label.clone(),
            sortable: self.sortable,
            ..GridColumn::default()
        };
        column.layout_id().is_some().then_some(column)
    }

    /// The columns for the fields a person chose, in the order chosen. An id that is no field, a repeated id and a field without a checked id are
    /// left out; at most [`MOST_COLUMNS`] columns. The same call serves every kind of table.
    pub fn columns_for(fields: &[GridField], chosen: &[&str]) -> Vec<GridColumn> {
        let mut out: Vec<GridColumn> = Vec::new();
        for id in chosen {
            let column = fields.iter().find(|f| f.id == *id).and_then(Self::column);
            if let Some(column) = column.filter(|c| !out.iter().any(|o| o.id == c.id)) {
                out.push(column);
            }
            if out.len() == MOST_COLUMNS {
                break;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(id: &str, label: &str) -> GridField {
        GridField {
            id: id.into(),
            label: label.into(),
            sortable: true,
        }
    }

    #[test]
    fn columns_follow_the_chosen_order_and_skip_unknown_repeated_and_bad_ids() {
        let fields = [
            field("name", "Name"),
            field("due", "Due"),
            field("Bad Id", "x"),
        ];
        let got = GridField::columns_for(&fields, &["due", "nope", "name", "due", "Bad Id"]);
        let ids: Vec<_> = got.iter().map(|c| c.id.as_deref()).collect();
        assert_eq!(ids, [Some("due"), Some("name")]);
        assert_eq!(got[0].label, "Due");
        assert!(got[0].sortable);
    }

    #[test]
    fn at_most_the_most_columns() {
        let names: Vec<String> = (0..40).map(|i| format!("f{i}")).collect();
        let fields: Vec<_> = names.iter().map(|n| field(n, n)).collect();
        let chosen: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(GridField::columns_for(&fields, &chosen).len(), MOST_COLUMNS);
    }
}
