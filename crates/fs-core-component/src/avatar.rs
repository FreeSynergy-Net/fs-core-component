//! The values of the block `avatar`: the round mark of a person or a thing, and a group of them, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record, no binding). The mark shows a picture BY NAME when there is one
//! (the engine finds the picture; nothing here loads a file), else the initials of the name; a presence dot is drawn only when the caller
//! knows the presence. [`AvatarGroup`] draws up to `max` marks overlapped and counts the rest as one `+N` (the variant `group`).

/// The name of the block.
pub const BLOCK: &str = "avatar";

/// The most marks a group ever draws, whatever its `max` says: the rest is counted.
pub const MOST_SHOWN: usize = 50;

/// How many marks a group draws when nothing else is said.
pub const DEFAULT_SHOWN: usize = 5;

/// How present a person is (drawn only when the caller knows it). Presence is personal data: the scene builder fills it only where the person's own presence rule allows it, and leaves it out otherwise. The four words are a closed set today; they move to words of the presence module when that module exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// Available.
    Online,
    /// Away for now.
    Away,
    /// Do not disturb.
    Busy,
    /// Not there.
    Offline,
}

impl Presence {
    /// The word of the state, as the scene names it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Away => "away",
            Self::Busy => "busy",
            Self::Offline => "offline",
        }
    }
}

/// What one mark shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Avatar {
    /// The key: what an event of the person names (the id of its scene node, never a record id).
    pub key: String,
    /// The name; its initials are drawn when there is no picture.
    pub name: String,
    /// The picture by name (a name the engine resolves), when there is one.
    pub picture: Option<String>,
    /// The presence, when the caller knows it.
    pub presence: Option<Presence>,
}

/// The letters drawn for `name`: the first letter or digit of the first and of the last word that has one, in capitals (one letter for
/// one word, `?` when there is none). Invisible characters, symbols and emoji are skipped; a letter keeps the combining marks after it.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace().filter_map(first_letter);
    let first = words.next();
    let last = words.next_back();
    match (first, last) {
        (Some(a), Some(b)) => format!("{a}{b}"),
        (Some(a), None) => a,
        _ => "?".to_owned(),
    }
}

fn first_letter(word: &str) -> Option<String> {
    let mut chars = word.chars().skip_while(|c| !c.is_alphanumeric());
    let head = chars.next()?;
    let mut out: String = head.to_uppercase().collect();
    out.extend(chars.take_while(|c| matches!(c, '\u{300}'..='\u{36F}')));
    Some(out)
}

impl Avatar {
    /// The letters drawn when there is no picture.
    pub fn initials(&self) -> String {
        initials(&self.name)
    }

    /// The states that are on, in the order of the contract file: none for a plain mark (`default` is the resting look, not listed).
    pub fn states(&self) -> Vec<&'static str> {
        Vec::new()
    }
}

/// Several marks (the variant `group`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarGroup {
    /// The people, in order.
    pub people: Vec<Avatar>,
    /// How many marks are drawn at most (never more than [`MOST_SHOWN`]).
    pub max: usize,
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self {
            people: Vec::new(),
            max: DEFAULT_SHOWN,
        }
    }
}

impl AvatarGroup {
    /// How many marks are drawn with a person in them.
    pub fn shown_count(&self) -> usize {
        self.people.len().min(self.max.min(MOST_SHOWN))
    }

    /// The people drawn as marks.
    pub fn shown(&self) -> &[Avatar] {
        &self.people[..self.shown_count()]
    }

    /// The people counted in the `+N` mark.
    pub fn hidden(&self) -> &[Avatar] {
        &self.people[self.shown_count()..]
    }

    /// The text of the count mark: `+N` (no words of its own, so it is the same in every language), or none when everyone is drawn.
    pub fn count_text(&self) -> Option<String> {
        let hidden = self.hidden().len();
        (hidden > 0).then(|| format!("+{hidden}"))
    }

    /// What is said for the row: the names of the people drawn, then the count.
    pub fn spoken(&self) -> String {
        let mut names: Vec<String> = self.shown().iter().map(|a| a.name.clone()).collect();
        names.extend(self.count_text());
        names.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockName, Catalog};

    fn person(name: &str) -> Avatar {
        Avatar {
            key: name.into(),
            name: name.into(),
            ..Avatar::default()
        }
    }

    #[test]
    fn the_block_has_its_parts_and_the_group_variant() {
        let catalog = Catalog::first_light();
        let block = catalog
            .get(&BlockName::parse(BLOCK).expect("name"))
            .expect("the block");
        for part in ["picture", "initials", "presence", "count"] {
            assert!(block.has_part(part), "{part}");
        }
        assert!(block.variants.iter().any(|v| v == "group"));
    }

    #[test]
    fn initials_are_the_first_and_the_last_word() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("ada"), "A");
        assert_eq!(initials("Ada King Lovelace"), "AL");
        assert_eq!(initials("  \u{200b} 42 \u{1F600} x"), "4X");
        assert_eq!(initials("\u{1F600} \u{200b}"), "?");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("e\u{301}mile zola"), "E\u{301}Z");
    }

    #[test]
    fn a_group_draws_up_to_max_and_counts_the_rest() {
        let group = AvatarGroup {
            people: (0..8).map(|n| person(&format!("P{n}"))).collect(),
            max: 5,
        };
        assert_eq!(group.shown().len(), 5);
        assert_eq!(group.hidden().len(), 3);
        assert_eq!(group.count_text().as_deref(), Some("+3"));
        assert_eq!(group.spoken(), "P0, P1, P2, P3, P4, +3");
    }

    #[test]
    fn a_small_group_has_no_count_and_max_never_passes_the_ceiling() {
        let few = AvatarGroup {
            people: vec![person("A"), person("B")],
            ..AvatarGroup::default()
        };
        assert_eq!(few.count_text(), None);
        assert_eq!(few.spoken(), "A, B");
        let many = AvatarGroup {
            people: (0..80).map(|n| person(&format!("P{n}"))).collect(),
            max: 1000,
        };
        assert_eq!(many.shown_count(), MOST_SHOWN);
        assert_eq!(many.hidden().len(), 30);
    }

    #[test]
    fn symbol_only_and_right_to_left_names_have_initials_by_the_same_rule() {
        assert_eq!(initials("\u{1F600}\u{1F600}"), "?");
        assert_eq!(initials("\u{2764} \u{1F44D}"), "?");
        assert_eq!(
            initials("\u{645}\u{62d}\u{645}\u{62f} \u{639}\u{644}\u{64a}"),
            "\u{645}\u{639}"
        );
        assert_eq!(initials("\u{5d3}\u{5d5}\u{5d3}"), "\u{5d3}");
    }

    #[test]
    fn presence_words_are_stable() {
        let all = [
            Presence::Online,
            Presence::Away,
            Presence::Busy,
            Presence::Offline,
        ];
        let words: Vec<&str> = all.iter().map(|p| p.word()).collect();
        assert_eq!(words, ["online", "away", "busy", "offline"]);
    }
}
