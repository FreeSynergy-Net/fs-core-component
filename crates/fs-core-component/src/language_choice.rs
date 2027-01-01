//! The block `language-choice`: what a window shows of the person's language choice (the language and the first weekday), and the
//! view of it that every window holds. Plain values and a live view; nothing here draws, and nothing here owns or writes the
//! choice: the person object's host owns the `language` part of `me` and sends the updates (the owner and its positions are its job).
//!
//! Pattern: Observer over the registry's live view (`fs_core_registry::live`) – a window holds a [`LanguageWindow`] (a view, never a
//! copy); a window that missed an update says so (English, with the refusal) instead of showing the old language as current.
//! Texts are not here: the block names text keys and the text kind resolves them at run time.

use std::sync::mpsc::Receiver;

use fs_core_registry::live::{Applied, LiveView, Owner, Refusal, Revision, Update, ViewEvent};
use fs_core_value::{CheckedName, Language};

/// The name of the block.
pub const BLOCK: &str = "language-choice";

/// The first weekdays a person can choose (`auto` leaves the week to the region).
pub const WEEK_START_CHOICES: [&str; 8] = ["auto", "mon", "tue", "wed", "thu", "fri", "sat", "sun"];

/// What the person chose: the language and the first weekday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageChoice {
    locale: Language,
    week_start: String,
}

impl LanguageChoice {
    /// The choice of a language and a first weekday; a week start that is not one of [`WEEK_START_CHOICES`] is `auto`.
    #[must_use]
    pub fn new(locale: Language, week_start: &str) -> Self {
        let lower = week_start.to_ascii_lowercase();
        let week_start = if WEEK_START_CHOICES.contains(&lower.as_str()) {
            lower
        } else {
            "auto".to_owned()
        };
        Self { locale, week_start }
    }

    /// The language as chosen.
    #[must_use]
    pub fn locale(&self) -> &Language {
        &self.locale
    }

    /// The first weekday as chosen (`auto`, `mon` .. `sun`).
    #[must_use]
    pub fn week_start(&self) -> &str {
        &self.week_start
    }

    /// The language with the first weekday inside it (`de` and `sun` give `de-u-fw-sun`): what the texts and the date names are
    /// asked with. The `fw` key of an existing `-u-` extension gets the value (a `fw` with no value of its own, 3 to 8 characters,
    /// gets one inserted); a `u` after a private-use `x` is no extension. With `auto` the language as chosen; the same when the
    /// tag with the week start would be longer than a language may be (the week start is then NOT carried: the window still shows
    /// the chosen language). A week start that is not one of [`WEEK_START_CHOICES`] was made `auto` by [`LanguageChoice::new`].
    #[must_use]
    pub fn effective(&self) -> Language {
        if self.week_start == "auto" {
            return self.locale.clone();
        }
        let tag = self.locale.as_str();
        let mut parts: Vec<&str> = tag.split('-').collect();
        let limit = parts
            .iter()
            .skip(1)
            .position(|p| p.eq_ignore_ascii_case("x"))
            .map_or(parts.len(), |n| n + 1);
        let value = self.week_start.as_str();
        if let Some(at) = parts[1..limit]
            .iter()
            .position(|p| p.eq_ignore_ascii_case("u"))
            .map(|n| n + 1)
        {
            let end = parts[at + 1..limit]
                .iter()
                .position(|p| p.len() == 1)
                .map_or(limit, |n| at + 1 + n);
            let fw = parts[at + 1..end]
                .iter()
                .position(|p| p.eq_ignore_ascii_case("fw"));
            if let Some(fw) = fw {
                let place = at + 1 + fw + 1;
                if parts
                    .get(place)
                    .is_some_and(|p| place < end && (3..=8).contains(&p.len()))
                {
                    parts[place] = value;
                } else {
                    parts.insert(place, value);
                }
            } else {
                parts.insert(end, value);
                parts.insert(end, "fw");
            }
        } else {
            parts.insert(limit, value);
            parts.insert(limit, "fw");
            parts.insert(limit, "u");
        }
        Language::parse(&parts.join("-")).unwrap_or_else(|_| self.locale.clone())
    }
}

/// What a window shows now: the language, and why it is not the owner's current one when it is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The language to ask texts and dates with: the owner's, or English while the view has none to give.
    pub locale: Language,
    /// The revision of the owner's choice this was read from; none while the view refuses.
    pub revision: Option<Revision>,
    /// Why the view refuses (waiting, behind, silent, gone); none when `locale` is the owner's.
    pub refusal: Option<Refusal>,
}

/// One window's view of the language choice.
pub struct LanguageWindow {
    view: LiveView<LanguageChoice>,
}

impl LanguageWindow {
    /// A window that has heard nothing yet. `owner` is the verified identity of the object host that serves the person's `me`
    /// object; `max_silence_ms` is the bound of the host (none: never silent).
    #[must_use]
    pub fn new(owner: Owner, max_silence_ms: Option<u64>) -> Self {
        Self {
            view: LiveView::new(owner, max_silence_ms),
        }
    }

    /// Takes one message of `from` (the sender the door client verified) at `now_ms`.
    pub fn apply(&self, from: &Owner, update: Update<LanguageChoice>, now_ms: u64) -> Applied {
        self.view.apply(from, update, now_ms)
    }

    /// The owner is alive (a heartbeat, or any verified message that changes nothing): the silence clock restarts.
    pub fn heard(&self, from: &Owner, now_ms: u64) {
        self.view.heard(from, now_ms);
    }

    /// True while the window has no usable choice and should ask the owner for a snapshot.
    pub fn needs_snapshot(&self) -> bool {
        self.view.needs_snapshot()
    }

    /// Hears every change of the window's view from now on (read again on `Changed`).
    pub fn subscribe(&self) -> Receiver<ViewEvent> {
        self.view.subscribe()
    }

    /// The language to show at `now_ms`: the owner's, or English with the refusal named; never the old language as current.
    pub fn shown(&self, now_ms: u64) -> Shown {
        match self.view.read(now_ms) {
            Ok(seen) => Shown {
                locale: seen.value.effective(),
                revision: Some(seen.revision),
                refusal: None,
            },
            Err(refusal) => Shown {
                locale: Language::english(),
                revision: None,
                refusal: Some(refusal),
            },
        }
    }
}
