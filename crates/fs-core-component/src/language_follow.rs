//! What a window derives from the language (its words, its date names), rebuilt once per revision and shared in between.
//!
//! Pattern: Memoize over the language window – the value is made again only when the revision, the language or the refusal state
//! changed.

use std::sync::{Arc, Mutex, PoisonError};

use fs_core_registry::live::Revision;
use fs_core_value::Language;

use crate::language_choice::LanguageWindow;

/// What the follower made last: for which revision and language, and the value.
type Made<W> = (Option<Revision>, Language, Arc<W>);

/// A value that follows the language of a window.
pub struct Follower<W> {
    build: Box<dyn Fn(&Language) -> W + Send + Sync>,
    cached: Mutex<Option<Made<W>>>,
}

impl<W> Follower<W> {
    /// A follower that makes its value from the language with `build`.
    pub fn new(build: impl Fn(&Language) -> W + Send + Sync + 'static) -> Self {
        Self {
            build: Box::new(build),
            cached: Mutex::new(None),
        }
    }

    /// The value for what `window` shows at `now_ms`; made again only when the revision or the language changed. The value is
    /// built outside the lock (a slow build never blocks another window's reader); when two threads build at once, the later
    /// store wins and both get a valid value.
    pub fn current(&self, window: &LanguageWindow, now_ms: u64) -> Arc<W> {
        let shown = window.shown(now_ms);
        {
            let cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((revision, locale, value)) = cached.as_ref()
                && *revision == shown.revision
                && *locale == shown.locale
            {
                return Arc::clone(value);
            }
        }
        let value = Arc::new((self.build)(&shown.locale));
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((shown.revision, shown.locale, Arc::clone(&value)));
        value
    }
}
