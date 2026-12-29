//! The values of the block `detail-page`: the page of one object (a task, a person), as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding); the drawer of an engine turns them into pixels.
//! A field with no value is shown with an empty value, never dropped, so the reader sees which fields the object has.

/// The name of the block.
pub const BLOCK: &str = "detail-page";

/// The most fields the page draws (data of the block).
pub const MOST_FIELDS: usize = 64;

/// One field of the object: its label and its value as displayed text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailField {
    /// The words of the label.
    pub label: String,
    /// The displayed value; empty when the object has none.
    pub value: String,
}

/// What a detail page shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailPage {
    /// The picture of the object (a picture NAME the engine and the host resolve; no bytes), when it has one.
    pub face: Option<String>,
    /// The title of the object.
    pub title: String,
    /// The line under the title, when there is one.
    pub summary: Option<String>,
    /// The state of the object (the word of its state), when there is one.
    pub state: Option<String>,
    /// The fields, in order.
    pub fields: Vec<DetailField>,
}

impl DetailPage {
    /// The fields as drawn: at most [`MOST_FIELDS`].
    pub fn shown_fields(&self) -> &[DetailField] {
        &self.fields[..self.fields.len().min(MOST_FIELDS)]
    }

    /// How many fields are NOT drawn (the page says so: the part `more` of the block).
    pub fn hidden(&self) -> usize {
        self.fields.len().saturating_sub(MOST_FIELDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_too_many_fields_shows_the_first_ones() {
        let page = DetailPage {
            fields: (0..70)
                .map(|n| DetailField {
                    label: format!("f{n}"),
                    value: String::new(),
                })
                .collect(),
            ..DetailPage::default()
        };
        assert_eq!(page.shown_fields().len(), MOST_FIELDS);
        assert_eq!(page.shown_fields()[0].label, "f0");
        assert_eq!(page.hidden(), 6);
    }
}
