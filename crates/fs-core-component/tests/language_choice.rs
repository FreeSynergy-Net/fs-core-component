//! Tests: the language choice and what a window shows of it (ported from the live language; the owner is the person object's job).

use std::sync::Arc;

use fs_core_component::Follower;
use fs_core_component::language_choice::{LanguageChoice, LanguageWindow};
use fs_core_registry::live::{Applied, Owner, Position, Refusal, Revision, Update};
use fs_core_value::{CheckedName, Language};

fn lang(text: &str) -> Language {
    Language::parse(text).expect("a language")
}

fn snapshot(position: u64, revision: u64, choice: &LanguageChoice) -> Update<LanguageChoice> {
    Update::Snapshot {
        position: Position(position),
        revision: Revision(revision),
        value: choice.clone(),
    }
}

fn owner() -> Owner {
    Owner::new("object-host")
}

#[test]
fn the_first_weekday_goes_into_the_language() {
    assert_eq!(
        LanguageChoice::new(lang("de"), "sun").effective().as_str(),
        "de-u-fw-sun"
    );
    assert_eq!(
        LanguageChoice::new(lang("de"), "auto").effective().as_str(),
        "de"
    );
    assert_eq!(
        LanguageChoice::new(lang("de"), "someday").week_start(),
        "auto"
    );
    assert_eq!(LanguageChoice::new(lang("de"), "MON").week_start(), "mon");
    assert_eq!(
        LanguageChoice::new(lang("en-u-fw-mon"), "sun")
            .effective()
            .as_str(),
        "en-u-fw-sun"
    );
    assert_eq!(
        LanguageChoice::new(lang("en-u-ca-iso8601"), "sun")
            .effective()
            .as_str(),
        "en-u-ca-iso8601-fw-sun"
    );
}

#[test]
fn a_window_shows_english_until_it_has_the_choice_then_the_owners_language() {
    let window = LanguageWindow::new(owner(), None);
    assert!(window.needs_snapshot());
    let waiting = window.shown(0);
    assert_eq!(waiting.locale, Language::english());
    assert!(waiting.refusal.is_some());
    let choice = LanguageChoice::new(lang("de"), "sun");
    assert!(matches!(
        window.apply(&owner(), snapshot(1, 1, &choice), 1),
        Applied::Accepted
    ));
    let shown = window.shown(2);
    assert_eq!(shown.locale.as_str(), "de-u-fw-sun");
    assert_eq!(shown.revision, Some(Revision(1)));
    assert_eq!(shown.refusal, None::<Refusal>);
}

#[test]
fn the_follower_builds_once_per_revision() {
    let window = LanguageWindow::new(owner(), None);
    let built = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = Arc::clone(&built);
    let follower = Follower::new(move |l: &Language| {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        l.to_string()
    });
    let first = follower.current(&window, 0);
    let again = follower.current(&window, 1);
    assert!(Arc::ptr_eq(&first, &again));
    let choice = LanguageChoice::new(lang("fr"), "auto");
    window.apply(&owner(), snapshot(1, 1, &choice), 2);
    assert_eq!(*follower.current(&window, 3), "fr");
    assert_eq!(built.load(std::sync::atomic::Ordering::SeqCst), 2);
}

fn eff(tag: &str, week: &str) -> String {
    LanguageChoice::new(lang(tag), week).effective().to_string()
}

#[test]
fn a_fw_key_without_a_value_gets_one_and_a_second_fw_is_never_added() {
    assert_eq!(eff("en-u-fw", "sun"), "en-u-fw-sun");
    assert_eq!(eff("en-u-fw-ca-buddhist", "sun"), "en-u-fw-sun-ca-buddhist");
    assert_eq!(
        eff("en-u-ca-buddhist-fw-mon", "sun"),
        "en-u-ca-buddhist-fw-sun"
    );
}

#[test]
fn a_u_inside_private_use_is_no_extension() {
    assert_eq!(eff("en-x-u-a", "sun"), "en-u-fw-sun-x-u-a");
    assert_eq!(eff("de-x-private", "mon"), "de-u-fw-mon-x-private");
}

#[test]
fn an_unknown_week_start_is_auto_and_a_tag_too_long_keeps_the_language_as_chosen() {
    assert_eq!(eff("de", "funday"), "de");
    let long = "de-u-ca-buddhist-nu-latn-hc-h23";
    assert_eq!(eff(long, "sun"), long);
}
