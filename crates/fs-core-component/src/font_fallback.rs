//! The font fallback of a text: which family sets which characters, as a pure plan.
//!
//! Pattern: Strategy + Port – the engine-free rule (take the first family of the ordered list that has the character; set consecutive characters
//! of one family as one run; count what no family has) lives here; WHETHER a family has a character is asked of a [`Coverage`] port that an engine
//! adapter implements over the fonts it can really draw (the adapter may use a font database; nothing here reads a font file or a system list).
//! The ordered list of families is an input: it is the `font` list of the person's theme (the theme owns the names and the order), never a second
//! list kept in the component.

/// What an engine says about the fonts it can draw.
pub trait Coverage {
    /// The family draws the character (a family it does not know draws nothing).
    fn covers(&self, family: &str, c: char) -> bool;
}

/// A stretch of text set in ONE family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The characters.
    pub text: String,
    /// The family that sets them; `None` when no family of the list has them (they stay a box and are counted by [`missing`]).
    pub family: Option<String>,
}

/// The family that sets a character: the first of `families` that covers it. Controls (line breaks and the like) and spaces go with the run
/// around them (see [`runs`]), so they are never asked.
fn family_of<'a>(families: &'a [String], coverage: &dyn Coverage, c: char) -> Option<&'a str> {
    families
        .iter()
        .map(String::as_str)
        .find(|f| coverage.covers(f, c))
}

/// Split `text` into runs by the family that sets each character. `families` is the ordered list (the main family first, then the fallbacks).
/// Whitespace and control characters never start a run of their own: they join the run before them (or the run after them at the start), so a
/// text of two families breaks only where a letter changes family. An empty list or an empty text gives no run family and one run (or none).
pub fn runs(text: &str, families: &[String], coverage: &dyn Coverage) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for c in text.chars() {
        let family = if c.is_whitespace() || c.is_control() {
            out.last().and_then(|r| r.family.clone())
        } else {
            family_of(families, coverage, c).map(str::to_owned)
        };
        match out.last_mut() {
            Some(last) if last.family == family => last.text.push(c),
            _ => out.push(Run {
                text: c.to_string(),
                family,
            }),
        }
    }
    out
}

/// How many characters no family of the list has (spaces and controls are not counted): the view can say so ("some characters cannot be shown").
pub fn missing(text: &str, families: &[String], coverage: &dyn Coverage) -> usize {
    text.chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .filter(|&c| family_of(families, coverage, c).is_none())
        .count()
}
