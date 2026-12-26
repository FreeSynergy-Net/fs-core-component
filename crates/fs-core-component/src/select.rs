//! The values of the block `select`: a button that shows the chosen options and opens the list of all of them, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no source, no record). An option is a key (the id of its scene node, never a
//! record id) and a label; which options are chosen is a flag of the option, so the value has one truth. With `multiple` several options may be
//! chosen; without it only the first chosen option is shown.

/// The name of the block.
pub const BLOCK: &str = "select";

/// The most options the open list draws (data of the block; a longer list is cut here, the filter narrows it before).
pub const MOST_OPTIONS: usize = 200;

/// One option of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectOption {
    /// The key: what an event of the person names (the id of the option node), never a record id.
    pub key: String,
    /// The displayed label.
    pub label: String,
    /// The option is chosen.
    pub chosen: bool,
}

/// What a select shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Select {
    /// The options, in order.
    pub options: Vec<SelectOption>,
    /// Several options may be chosen at once.
    pub multiple: bool,
    /// The list is open.
    pub open: bool,
}

impl Select {
    /// The labels shown on the button: every chosen option with `multiple`, else only the first chosen one.
    pub fn shown(&self) -> Vec<&str> {
        let chosen = self
            .options
            .iter()
            .filter(|o| o.chosen)
            .map(|o| o.label.as_str());
        if self.multiple {
            chosen.collect()
        } else {
            chosen.take(1).collect()
        }
    }

    /// The options of the open list: at most [`MOST_OPTIONS`].
    pub fn listed(&self) -> &[SelectOption] {
        &self.options[..self.options.len().min(MOST_OPTIONS)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(key: &str, label: &str, chosen: bool) -> SelectOption {
        SelectOption {
            key: key.into(),
            label: label.into(),
            chosen,
        }
    }

    #[test]
    fn a_single_select_shows_only_the_first_chosen_option() {
        let s = Select {
            options: vec![
                option("1", "A", false),
                option("2", "B", true),
                option("3", "C", true),
            ],
            ..Select::default()
        };
        assert_eq!(s.shown(), ["B"]);
    }

    #[test]
    fn a_multiple_select_shows_every_chosen_option_in_order() {
        let s = Select {
            options: vec![
                option("1", "A", true),
                option("2", "B", false),
                option("3", "C", true),
            ],
            multiple: true,
            open: false,
        };
        assert_eq!(s.shown(), ["A", "C"]);
    }

    #[test]
    fn nothing_chosen_shows_nothing_and_a_long_list_is_cut() {
        let s = Select {
            options: (0..MOST_OPTIONS + 5)
                .map(|i| option(&i.to_string(), "x", false))
                .collect(),
            ..Select::default()
        };
        assert_eq!(s.shown(), Vec::<&str>::new());
        assert_eq!(s.listed().len(), MOST_OPTIONS);
    }
}
