//! The values of the block `detail-page`: the page of one object (a task, a person), as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding); the drawer of an engine turns them into pixels.
//! The page has a head (title, summary, state, a mark line, a face: the avatar of the object) and sections of fields under their headings. A field has one
//! label and any number of values (two e-mails are two values under one label); a field with no value is shown with one empty value,
//! never dropped, so the reader sees which fields the object has. In the state `editing` every field is a [`FormField`] row (the one input
//! of the component line), so a page has no input of its own.

use crate::avatar::Avatar;
use crate::form_field::{FieldVariant, FormField};

/// The name of the block.
pub const BLOCK: &str = "detail-page";

/// The most fields the page draws, over all sections (data of the block).
pub const MOST_FIELDS: usize = 64;

/// The most values of one field the page draws (data of the block; the rest is cut, never typed over).
pub const MOST_VALUES: usize = 16;

/// The longest name of an icon.
pub const ICON_NAME_MAX: usize = 32;

/// Whether `name` is a plain icon name: lower-case ASCII letters and digits in words joined by single hyphens, at most
/// [`ICON_NAME_MAX`] bytes. Nothing else may become part of a class of the look (a space would attach the classes of other blocks).
pub fn icon_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= ICON_NAME_MAX
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// One field of the object: its label, its values as displayed text and the name of its symbol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailField {
    /// The words of the label.
    pub label: String,
    /// The displayed values, in order; empty (or only empty texts) shows one empty value.
    pub values: Vec<String>,
    /// The name of the icon that says what the field holds (a mail, a phone), when there is one. A name, never a kind of ours: the
    /// module that owns the type chooses it.
    pub icon: Option<String>,
}

impl DetailField {
    /// A field with one value.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            values: vec![value.into()],
            icon: None,
        }
    }

    /// The icon name when it is a plain name ([`icon_name_ok`]), else none: a name that is not plain never reaches a class.
    pub fn icon_name(&self) -> Option<&str> {
        self.icon.as_deref().filter(|n| icon_name_ok(n))
    }

    /// The values that are drawn: the not empty ones, at most [`MOST_VALUES`]; when none is, one empty text (the field stays visible).
    pub fn shown_values(&self) -> Vec<&str> {
        let shown: Vec<&str> = self
            .values
            .iter()
            .map(String::as_str)
            .filter(|v| !v.trim().is_empty())
            .take(MOST_VALUES)
            .collect();
        if shown.is_empty() { vec![""] } else { shown }
    }

    /// How many not empty values are NOT drawn (past [`MOST_VALUES`]).
    pub fn hidden_values(&self) -> usize {
        self.values
            .iter()
            .filter(|v| !v.trim().is_empty())
            .count()
            .saturating_sub(MOST_VALUES)
    }

    /// The field may be typed into: every value is drawn, so a save drops none. A field over the cap is only read.
    pub fn editable(&self) -> bool {
        self.hidden_values() == 0
    }

    /// This field as rows of the form-field block: ONE row per shown value, so a field with several values offers every one of them and a
    /// save drops none. `variant` says whether they are typed or only read.
    pub fn form_rows(&self, variant: FieldVariant) -> Vec<FormField> {
        // a field that is cut is never offered for typing: a save would drop the values past the cut
        let variant = if self.editable() {
            variant
        } else {
            FieldVariant::Display
        };
        self.shown_values()
            .into_iter()
            .map(|value| FormField {
                label: self.label.clone(),
                value: value.to_owned(),
                variant,
                ..FormField::default()
            })
            .collect()
    }
}

/// Fields that belong together, under a heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailSection {
    /// The heading; empty shows none.
    pub title: String,
    /// The fields, in order.
    pub fields: Vec<DetailField>,
}

/// What a detail page shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DetailPage {
    /// The title of the object.
    pub title: String,
    /// The line under the title, when there is one.
    pub summary: Option<String>,
    /// The state of the object (the word of its state), when there is one.
    pub state: Option<String>,
    /// A mark that must be seen at once (the words of the kind of actor, for example of an AI), when there is one.
    pub mark: Option<String>,
    /// The face of the object (the avatar of the component line), when there is one; the engine draws it with the drawer of the block
    /// `avatar`, so the page has no picture code of its own.
    pub face: Option<Avatar>,
    /// The sections, in order.
    pub sections: Vec<DetailSection>,
    /// The page is in the state `editing`: its fields are form rows to type into.
    pub editing: bool,
}

impl DetailPage {
    /// The sections as drawn: the fields are counted over all sections and cut at [`MOST_FIELDS`]; a section with no field left is not
    /// drawn.
    pub fn shown_sections(&self) -> Vec<DetailSection> {
        let mut left = MOST_FIELDS;
        let mut shown = Vec::new();
        for section in &self.sections {
            let take = section.fields.len().min(left);
            if take == 0 && !section.fields.is_empty() {
                break;
            }
            left -= take;
            shown.push(DetailSection {
                title: section.title.clone(),
                fields: section.fields[..take].to_vec(),
            });
        }
        shown
    }

    /// How many fields are NOT drawn (the page says so: the part `more` of the block).
    pub fn hidden(&self) -> usize {
        let all: usize = self.sections.iter().map(|s| s.fields.len()).sum();
        all.saturating_sub(MOST_FIELDS)
    }

    /// The state words that are on: `editing` when the page is edited.
    pub fn states(&self) -> Vec<&'static str> {
        if self.editing {
            vec!["editing"]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockName, Catalog};

    fn fields(count: usize) -> Vec<DetailField> {
        (0..count)
            .map(|n| DetailField::new(format!("f{n}"), ""))
            .collect()
    }

    #[test]
    fn a_page_with_too_many_fields_shows_the_first_ones_over_all_sections() {
        let page = DetailPage {
            sections: vec![
                DetailSection {
                    title: "a".into(),
                    fields: fields(40),
                },
                DetailSection {
                    title: "b".into(),
                    fields: fields(30),
                },
                DetailSection {
                    title: "c".into(),
                    fields: fields(5),
                },
            ],
            ..DetailPage::default()
        };
        let shown = page.shown_sections();
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].fields.len(), 40);
        assert_eq!(shown[1].fields.len(), 24);
        assert_eq!(page.hidden(), 11);
    }

    #[test]
    fn a_field_without_a_value_stays_visible_with_one_empty_value() {
        let field = DetailField {
            label: "Phone".into(),
            values: vec![String::new(), "  ".into()],
            icon: None,
        };
        assert_eq!(field.shown_values(), [""]);
        let two = DetailField {
            values: vec!["a@x".into(), String::new(), "b@x".into()],
            ..field
        };
        assert_eq!(two.shown_values(), ["a@x", "b@x"]);
    }

    #[test]
    fn a_field_is_one_form_row_per_value_and_the_editing_state_is_a_state_of_the_block() {
        let field = DetailField {
            label: "Mail".into(),
            values: vec!["a@x".into(), "b@x".into()],
            icon: None,
        };
        let rows = field.form_rows(FieldVariant::Input);
        let values: Vec<&str> = rows.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(values, ["a@x", "b@x"]);
        assert!(rows.iter().all(|r| r.variant == FieldVariant::Input));
        let page = DetailPage {
            editing: true,
            ..DetailPage::default()
        };
        let catalog = Catalog::first_light();
        let block = catalog
            .get(&BlockName::parse(BLOCK).expect("name"))
            .expect("the block");
        for state in page.states() {
            assert!(block.has_state(state), "{state} is no state of the block");
        }
    }

    #[test]
    fn only_a_plain_icon_name_is_kept_and_a_field_has_a_bounded_count_of_values() {
        for good in ["mail", "phone-call", "x2"] {
            assert!(icon_name_ok(good), "{good}");
        }
        for bad in [
            "",
            "Mail",
            "a b",
            "a  b",
            "-a",
            "a-",
            "a--b",
            "a_b",
            "a.b",
            "trusted-prompt fs-trusted",
            &"a".repeat(ICON_NAME_MAX + 1),
        ] {
            assert!(!icon_name_ok(bad), "{bad:?}");
        }
        let mut field = DetailField::new("x", "v");
        field.icon = Some("a b".into());
        assert_eq!(field.icon_name(), None);
        field.icon = Some("mail".into());
        assert_eq!(field.icon_name(), Some("mail"));
        field.values = (0..40).map(|n| format!("v{n}")).collect();
        assert_eq!(field.shown_values().len(), MOST_VALUES);
        assert_eq!(field.hidden_values(), 24);
        assert!(!field.editable());
        let rows = field.form_rows(FieldVariant::Input);
        assert_eq!(rows.len(), MOST_VALUES);
        assert!(rows.iter().all(|r| r.variant == FieldVariant::Display));
        field.values.truncate(MOST_VALUES);
        assert!(field.editable());
    }
}
