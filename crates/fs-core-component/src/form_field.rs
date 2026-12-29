//! The values of the block `form-field`: one row of a form or of a detail view, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding). The row has a label, a value to read or an input to
//! type into, choices (a set of options with a tick each), a hint and the states the block names. A state is a flag of the value, so there is
//! one truth: [`FormField::states`] names the active ones in the order of the contract file, and every name is a state of the block.
//! The variant `display` is a key and value row (the label is the key): no input, no choices, no hint; a row with choices shows the labels
//! of the ticked ones as its value ([`FormField::display_value`]). The words (`label`, `hint`, `problem`, `placeholder`) arrive resolved: the
//! scene builder turns text objects into displayed text before the scene, so a value here is never a key of a text.

/// The name of the block.
pub const BLOCK: &str = "form-field";

/// The most choices the row draws (data of the block; a longer set is cut here, a filter narrows it before).
pub const MOST_CHOICES: usize = 50;

/// One choice of the row: a key (the id of its scene node, never a record id), the label and whether it is ticked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldChoice {
    /// The key: what an event of the person names.
    pub key: String,
    /// The displayed label.
    pub label: String,
    /// The choice is ticked.
    pub checked: bool,
}

/// The variant of the row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldVariant {
    /// A row to type into (the default).
    #[default]
    Input,
    /// The variant `display`: a key and value row to read; the label is the key.
    Display,
}

/// What a form row shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormField {
    /// The key of the row: what an event of the person names (the id of its scene node, never a record id); empty when the row has none.
    pub key: String,
    /// The words of the label.
    pub label: String,
    /// The displayed value (what is typed, or what is read); empty when there is none. A secret arrives masked, never in the clear.
    pub value: String,
    /// The text shown in an empty input (the setting `placeholder`), when there is one.
    pub placeholder: Option<String>,
    /// The choices, in order; with choices the row shows them instead of one input.
    pub choices: Vec<FieldChoice>,
    /// The line under the input that tells what to enter, when there is one.
    pub hint: Option<String>,
    /// The words that say what is wrong (state `invalid`); the row is invalid exactly when this is there.
    pub problem: Option<String>,
    /// A value is needed (state `required`).
    pub required: bool,
    /// The row cannot be changed (state `disabled`).
    pub disabled: bool,
    /// The input has the focus of the keys (state `focus`).
    pub focused: bool,
    /// The variant of the row.
    pub variant: FieldVariant,
}

impl FormField {
    /// The event of a gesture on this row: none for a row with no key, a disabled row and a display row (nothing can be typed into them).
    pub fn event(
        &self,
        gesture: crate::field_event::FieldGesture,
    ) -> Option<crate::field_event::FieldEvent> {
        if self.disabled || self.variant == FieldVariant::Display {
            return None;
        }
        crate::field_event::FieldEvent::of(&self.key, gesture)
    }

    /// The states that are on, in the order of the contract file (`required`, `invalid`, `disabled`, `focus`, `checked`). `checked` is on
    /// when at least one choice is ticked.
    pub fn states(&self) -> Vec<&'static str> {
        let mut on = Vec::new();
        if self.required {
            on.push("required");
        }
        if self.problem.is_some() {
            on.push("invalid");
        }
        if self.disabled {
            on.push("disabled");
        }
        if self.focused {
            on.push("focus");
        }
        if self.choices.iter().any(|c| c.checked) {
            on.push("checked");
        }
        on
    }

    /// The choices as drawn: at most [`MOST_CHOICES`].
    pub fn shown_choices(&self) -> &[FieldChoice] {
        &self.choices[..self.choices.len().min(MOST_CHOICES)]
    }

    /// How many choices are NOT drawn.
    pub fn hidden_choices(&self) -> usize {
        self.choices.len().saturating_sub(MOST_CHOICES)
    }

    /// The row has no value and no tick: the input shows its placeholder.
    pub fn is_empty(&self) -> bool {
        self.value.is_empty() && !self.choices.iter().any(|c| c.checked)
    }

    /// How many ticked choices are NOT drawn (past [`MOST_CHOICES`]): the row says so, a tick is never hidden silently.
    pub fn hidden_checked(&self) -> usize {
        self.choices
            .iter()
            .skip(MOST_CHOICES)
            .filter(|c| c.checked)
            .count()
    }

    /// The value of the display variant: the value, or the labels of the first [`MOST_CHOICES`] ticked choices joined by a comma when the value
    /// is empty (the separator comes from the words source later).
    pub fn display_value(&self) -> String {
        if self.value.is_empty() {
            self.choices
                .iter()
                .filter(|c| c.checked)
                .take(MOST_CHOICES)
                .map(|c| c.label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            self.value.clone()
        }
    }

    /// The text of the input as drawn: the value, or the placeholder while the value is empty (`None` when there is neither).
    pub fn input_text(&self) -> Option<&str> {
        if self.value.is_empty() {
            self.placeholder.as_deref()
        } else {
            Some(&self.value)
        }
    }

    /// The words under the row: the problem when the row is invalid (it wins over the hint), else the hint. A display row has none.
    pub fn note(&self) -> Option<&str> {
        if self.variant == FieldVariant::Display {
            return None;
        }
        self.problem.as_deref().or(self.hint.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockName, Catalog};

    fn choice(key: &str, checked: bool) -> FieldChoice {
        FieldChoice {
            key: key.into(),
            label: key.into(),
            checked,
        }
    }

    #[test]
    fn every_state_named_is_a_state_of_the_block() {
        let catalog = Catalog::first_light();
        let block = catalog
            .get(&BlockName::parse(BLOCK).expect("name"))
            .expect("the block");
        let all = FormField {
            problem: Some("too short".into()),
            required: true,
            disabled: true,
            focused: true,
            choices: vec![choice("a", true)],
            ..FormField::default()
        };
        assert_eq!(
            all.states(),
            ["required", "invalid", "disabled", "focus", "checked"]
        );
        for state in all.states() {
            assert!(block.has_state(state), "{state} is no state of the block");
        }
    }

    #[test]
    fn a_keyed_row_emits_its_events_and_an_unkeyed_row_none() {
        use crate::field_event::{FieldEvent, FieldGesture};
        let keyed = FormField {
            key: "7".into(),
            ..FormField::default()
        };
        assert_eq!(
            keyed.event(FieldGesture::FocusIn),
            Some(FieldEvent::FocusMoved {
                field_key: "7".into()
            })
        );
        assert_eq!(FormField::default().event(FieldGesture::FocusIn), None);
        let disabled = FormField {
            key: "7".into(),
            disabled: true,
            ..FormField::default()
        };
        assert_eq!(disabled.event(FieldGesture::Typed("x".into())), None);
        let display = FormField {
            key: "7".into(),
            variant: FieldVariant::Display,
            ..FormField::default()
        };
        assert_eq!(display.event(FieldGesture::FocusIn), None);
    }

    #[test]
    fn a_plain_row_has_no_state_and_the_problem_wins_over_the_hint() {
        let mut row = FormField {
            hint: Some("your name".into()),
            ..FormField::default()
        };
        assert_eq!(row.states(), Vec::<&str>::new());
        assert_eq!(row.note(), Some("your name"));
        row.problem = Some("empty".into());
        assert_eq!(row.note(), Some("empty"));
        row.variant = FieldVariant::Display;
        assert_eq!(row.note(), None);
    }

    #[test]
    fn an_empty_input_shows_its_placeholder_and_a_value_hides_it() {
        let mut row = FormField {
            placeholder: Some("name".into()),
            ..FormField::default()
        };
        assert!(row.is_empty());
        assert_eq!(row.input_text(), Some("name"));
        row.value = "Ada".into();
        assert!(!row.is_empty());
        assert_eq!(row.input_text(), Some("Ada"));
        assert_eq!(FormField::default().input_text(), None);
    }

    #[test]
    fn a_ticked_choice_past_the_cut_is_counted_and_a_display_row_names_the_ticked_ones() {
        let mut row = FormField {
            choices: (0..60)
                .map(|n| choice(&format!("c{n}"), n == 5 || n == 55))
                .collect(),
            ..FormField::default()
        };
        assert_eq!(row.hidden_checked(), 1);
        assert!(row.display_value().starts_with("c5, c55"));
        row.value = "typed".into();
        assert_eq!(row.display_value(), "typed");
    }

    #[test]
    fn too_many_choices_show_the_first_ones_and_count_the_rest() {
        let row = FormField {
            choices: (0..60).map(|n| choice(&format!("c{n}"), false)).collect(),
            ..FormField::default()
        };
        assert_eq!(row.shown_choices().len(), MOST_CHOICES);
        assert_eq!(row.hidden_choices(), 10);
    }
}
