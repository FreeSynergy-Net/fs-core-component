//! The events of a form row: what a person did to a field, as plain values the layer above the scene reads.
//!
//! Pattern: Value Object – a closed enum of two events; no handler, no record, no engine type. The engine owns the node ids and the drawer
//! records the field key of each input node it draws; the engine side turns a gesture on such a node into a [`FieldGesture`] and asks
//! [`FieldEvent::of`] for the event. A field with no key (an empty key) emits nothing, so a row nobody can name is never edited by accident.

/// The most bytes of typed text one event carries; a longer text is refused (the host keeps its own bound on what it stores).
pub const MOST_TEXT_BYTES: usize = 64 * 1024;

/// A gesture on the input of a field, as the model knows it (the engine side maps its own gestures to these two). `Debug` prints the length of
/// the typed text, never the text (it may be a secret on its way into a field).
#[derive(Clone, PartialEq, Eq)]
pub enum FieldGesture {
    /// Text was typed into the field: the text as it is now.
    Typed(String),
    /// The field got the focus of the keys.
    FocusIn,
}

/// What happened to a field, named by its key. `Debug` prints the length of the text, never the text.
#[derive(Clone, PartialEq, Eq)]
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

impl std::fmt::Debug for FieldGesture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Typed(text) => write!(f, "Typed({} bytes)", text.len()),
            Self::FocusIn => f.write_str("FocusIn"),
        }
    }
}

impl std::fmt::Debug for FieldEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FieldEdited { field_key, text } => f
                .debug_struct("FieldEdited")
                .field("field_key", field_key)
                .field("text", &format_args!("{} bytes", text.len()))
                .finish(),
            Self::FocusMoved { field_key } => f
                .debug_struct("FocusMoved")
                .field("field_key", field_key)
                .finish(),
        }
    }
}

impl FieldEvent {
    /// The event of a gesture on the field named `field_key`; none for a field with no key, and none for typed text over [`MOST_TEXT_BYTES`].
    /// This function knows nothing of the row: a caller that has the row asks [`crate::form_field::FormField::event`], which also gives none
    /// for a disabled row and a display row. An engine that calls `of` directly skips that rule and must apply it itself.
    pub fn of(field_key: &str, gesture: FieldGesture) -> Option<Self> {
        if field_key.is_empty() {
            return None;
        }
        if matches!(&gesture, FieldGesture::Typed(text) if text.len() > MOST_TEXT_BYTES) {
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
    fn debug_prints_the_length_of_the_text_never_the_text() {
        let gesture = FieldGesture::Typed("hunter2".into());
        assert_eq!(format!("{gesture:?}"), "Typed(7 bytes)");
        let event = FieldEvent::of("pw", gesture).expect("event");
        let shown = format!("{event:?}");
        assert!(
            shown.contains("7 bytes") && !shown.contains("hunter2"),
            "{shown}"
        );
    }

    #[test]
    fn typed_text_over_the_bound_is_refused() {
        let at = "a".repeat(MOST_TEXT_BYTES);
        let over = "a".repeat(MOST_TEXT_BYTES + 1);
        assert!(FieldEvent::of("k", FieldGesture::Typed(at)).is_some());
        assert_eq!(FieldEvent::of("k", FieldGesture::Typed(over)), None);
    }

    #[test]
    fn an_empty_text_is_still_an_edit() {
        // the person deleted everything: the field changed to empty, which is not "no event"
        let event = FieldEvent::of("a", FieldGesture::Typed(String::new())).expect("event");
        assert!(event.changes_value());
    }
}
