//! The events of a form row: what a person did to a field, as plain values the layer above the scene reads.
//!
//! Pattern: Value Object – a closed enum of two events; no handler, no record, no engine type. The engine owns the node ids and the drawer
//! records the field key of each input node it draws; the engine side turns a gesture on such a node into a [`FieldGesture`] and asks
//! [`FieldEvent::of`] for the event. A field with no key (an empty key) emits nothing, so a row nobody can name is never edited by accident.

/// A gesture on the input of a field, as the model knows it (the engine side maps its own gestures to these two).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldGesture {
    /// Text was typed into the field: the text as it is now.
    Typed(String),
    /// The field got the focus of the keys.
    FocusIn,
}

/// What happened to a field, named by its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldEvent {
    /// The text of the field changed.
    FieldEdited {
        /// The key of the field (what the drawer recorded for its node).
        field_key: String,
        /// The text now.
        text: String,
    },
    /// The focus moved onto the field.
    FocusMoved {
        /// The key of the field.
        field_key: String,
    },
}

impl FieldEvent {
    /// The event of a gesture on the field named `field_key`; none for a field with no key.
    pub fn of(field_key: &str, gesture: FieldGesture) -> Option<Self> {
        if field_key.is_empty() {
            return None;
        }
        let field_key = field_key.to_owned();
        Some(match gesture {
            FieldGesture::Typed(text) => Self::FieldEdited { field_key, text },
            FieldGesture::FocusIn => Self::FocusMoved { field_key },
        })
    }

    /// The key of the field the event is about.
    pub fn field_key(&self) -> &str {
        match self {
            Self::FieldEdited { field_key, .. } | Self::FocusMoved { field_key } => field_key,
        }
    }

    /// The event changes a value (an edit), not only the focus.
    pub const fn changes_value(&self) -> bool {
        matches!(self, Self::FieldEdited { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_is_an_edit_and_a_focus_in_is_a_focus_move() {
        assert_eq!(
            FieldEvent::of("name", FieldGesture::Typed("Ada".into())),
            Some(FieldEvent::FieldEdited {
                field_key: "name".into(),
                text: "Ada".into()
            })
        );
        assert_eq!(
            FieldEvent::of("name", FieldGesture::FocusIn),
            Some(FieldEvent::FocusMoved {
                field_key: "name".into()
            })
        );
    }

    #[test]
    fn a_field_with_no_key_emits_nothing() {
        assert_eq!(FieldEvent::of("", FieldGesture::Typed("x".into())), None);
        assert_eq!(FieldEvent::of("", FieldGesture::FocusIn), None);
    }

    #[test]
    fn the_key_and_the_kind_of_an_event_are_readable() {
        let edit = FieldEvent::of("a", FieldGesture::Typed(String::new())).expect("event");
        let focus = FieldEvent::of("b", FieldGesture::FocusIn).expect("event");
        assert_eq!((edit.field_key(), edit.changes_value()), ("a", true));
        assert_eq!((focus.field_key(), focus.changes_value()), ("b", false));
    }

    #[test]
    fn an_empty_text_is_still_an_edit() {
        // the person deleted everything: the field changed to empty, which is not "no event"
        let event = FieldEvent::of("a", FieldGesture::Typed(String::new())).expect("event");
        assert!(event.changes_value());
    }
}
