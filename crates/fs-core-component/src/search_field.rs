//! The values of the block `search-field`: a one-line input for a search, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding). The field has the text that is typed, a placeholder,
//! an optional count of what the query found and the states the block names. A state is a flag of the value, so there is one truth:
//! [`SearchField::states`] names the active ones in the order of the contract file, and every name is a state of the block.

/// The name of the block.
pub const BLOCK: &str = "search-field";

/// The most characters of the query the field draws (data of the block; a longer text is cut for the drawing only, the page keeps all).
pub const MOST_QUERY_CHARS: usize = 256;

/// What a search field shows. `Debug` shows the length of the query, never the query: it is a person's words and must not reach a log or a
/// failed test.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SearchField {
    /// The text that is typed now; empty when there is none.
    pub query: String,
    /// The text shown in an empty field (the setting `placeholder`), when there is one.
    pub placeholder: Option<String>,
    /// How many records the query found, when the page counts them (shown beside the field while the query is not empty and the search
    /// is not running).
    pub hits: Option<usize>,
    /// The search is running (state `busy`).
    pub busy: bool,
    /// The field cannot be changed (state `disabled`).
    pub disabled: bool,
    /// The field has the focus of the keys (state `focus`).
    pub focused: bool,
}

impl std::fmt::Debug for SearchField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchField")
            .field("query_chars", &self.query.chars().count())
            .field("placeholder", &self.placeholder)
            .field("hits", &self.hits)
            .field("busy", &self.busy)
            .field("disabled", &self.disabled)
            .field("focused", &self.focused)
            .finish()
    }
}

impl SearchField {
    /// The states that are on, in the order of the contract file (`focus`, `filled`, `busy`, `disabled`). `filled` is on when the query is
    /// not empty.
    pub fn states(&self) -> Vec<&'static str> {
        let mut on = Vec::new();
        if self.focused {
            on.push("focus");
        }
        if !self.query.is_empty() {
            on.push("filled");
        }
        if self.busy {
            on.push("busy");
        }
        if self.disabled {
            on.push("disabled");
        }
        on
    }

    /// The query is empty: the field shows its placeholder.
    pub fn is_empty(&self) -> bool {
        self.query.is_empty()
    }

    /// The text of the field as drawn: the query (at most [`MOST_QUERY_CHARS`] characters), or the placeholder while the query is empty
    /// (`None` when there is neither).
    pub fn input_text(&self) -> Option<&str> {
        if self.query.is_empty() {
            return self.placeholder.as_deref();
        }
        let end = self
            .query
            .char_indices()
            .nth(MOST_QUERY_CHARS)
            .map_or(self.query.len(), |(at, _)| at);
        Some(&self.query[..end])
    }

    /// The part `clear` is drawn: there is a query and the field can be changed.
    pub fn clear_offered(&self) -> bool {
        !self.query.is_empty() && !self.disabled
    }

    /// The count drawn beside the field: the number of hits while the query is not empty and the search is not running.
    pub fn shown_hits(&self) -> Option<usize> {
        if self.query.is_empty() || self.busy {
            return None;
        }
        self.hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockName, Catalog};

    #[test]
    fn every_state_named_is_a_state_of_the_block() {
        let catalog = Catalog::first_light();
        let block = catalog
            .get(&BlockName::parse(BLOCK).expect("name"))
            .expect("the block");
        let all = SearchField {
            query: "ada".into(),
            busy: true,
            disabled: true,
            focused: true,
            ..SearchField::default()
        };
        assert_eq!(all.states(), ["focus", "filled", "busy", "disabled"]);
        for state in all.states() {
            assert!(block.has_state(state), "{state} is no state of the block");
        }
    }

    #[test]
    fn debug_shows_the_length_of_the_query_and_never_the_query() {
        let field = SearchField {
            query: "secret words".into(),
            hits: Some(2),
            ..SearchField::default()
        };
        let shown = format!("{field:?}");
        assert!(!shown.contains("secret"), "{shown}");
        assert!(shown.contains("query_chars: 12"), "{shown}");
    }

    #[test]
    fn a_plain_field_has_no_state() {
        assert_eq!(SearchField::default().states(), Vec::<&str>::new());
    }

    #[test]
    fn an_empty_field_shows_its_placeholder_and_a_query_hides_it() {
        let mut field = SearchField {
            placeholder: Some("search".into()),
            ..SearchField::default()
        };
        assert!(field.is_empty());
        assert_eq!(field.input_text(), Some("search"));
        field.query = "ada".into();
        assert!(!field.is_empty());
        assert_eq!(field.input_text(), Some("ada"));
        assert_eq!(SearchField::default().input_text(), None);
    }

    #[test]
    fn a_long_query_is_cut_by_characters_never_inside_one() {
        let field = SearchField {
            query: "\u{e9}".repeat(MOST_QUERY_CHARS + 10),
            ..SearchField::default()
        };
        let shown = field.input_text().expect("text");
        assert_eq!(shown.chars().count(), MOST_QUERY_CHARS);
        let exact = SearchField {
            query: "x".repeat(MOST_QUERY_CHARS),
            ..SearchField::default()
        };
        assert_eq!(exact.input_text().map(str::len), Some(MOST_QUERY_CHARS));
    }

    #[test]
    fn the_clear_part_is_offered_only_for_a_query_in_a_field_that_can_change() {
        let mut field = SearchField::default();
        assert!(!field.clear_offered());
        field.query = "a".into();
        assert!(field.clear_offered());
        field.disabled = true;
        assert!(!field.clear_offered());
    }

    #[test]
    fn the_hits_show_only_for_a_query_and_not_while_the_search_runs() {
        let mut field = SearchField {
            hits: Some(3),
            ..SearchField::default()
        };
        assert_eq!(field.shown_hits(), None);
        field.query = "a".into();
        assert_eq!(field.shown_hits(), Some(3));
        field.busy = true;
        assert_eq!(field.shown_hits(), None);
        field.busy = false;
        field.hits = None;
        assert_eq!(field.shown_hits(), None);
    }
}
