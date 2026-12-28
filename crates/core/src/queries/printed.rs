//! The printed words of what's resolving or waiting to: an ability's own
//! text, a spell's card's, and for a delayed or reflexive triggered ability
//! (rules 603.7, 603.12), which is no ability of a card's own, the sentences
//! of the text that created it that are about it ("When that creature dies
//! this turn, you earthbend 4.").
//!
//! Which sentences those are is read off the wording rules text has for the
//! moment it triggers ([`wordings`]). When more than one could be it, all of
//! them are shown: more of the card's words, never other ones.

use std::borrow::Cow;

use super::abilities::{english_text, without_reminder};
use super::describe::{
    self, capitalized, describe_effect, describe_resolution_cost, may_clause, optional_description,
    short,
};
use crate::ability::{Ability, Cost};
use crate::card::{CardDefinition, OracleId};
use crate::effect::{Effect, ResolutionCost};
use crate::engine::resolve::resolving;
use crate::i18n::{self, tr};
use crate::ids::ObjectId;
use crate::state::{
    CreatedBy, Decision, DelayedAt, DelayedTrigger, EffectOrigin, GameState, Resolving,
    TriggersWhen,
};

/// One sentence of a card's text.
struct Sentence {
    text: String,
    /// Its words alone, in lowercase with a space around each, "whenever" as
    /// "when".
    words: String,
    /// Reminder text: a whole sentence in parentheses.
    reminder: bool,
    /// The last of its paragraph.
    last: bool,
}

impl Sentence {
    fn new(text: &str, last: bool) -> Sentence {
        let text = text.trim();
        let reminder = text.starts_with('(') && text.ends_with(')');
        let plain: String = text
            .to_lowercase()
            .chars()
            .map(|c| match c {
                '’' => '\'',
                c if c.is_alphanumeric() || c == '\'' => c,
                _ => ' ',
            })
            .collect();
        let words: Vec<&str> = plain
            .split_whitespace()
            .map(|w| if w == "whenever" { "when" } else { w })
            .collect();
        Sentence {
            text: text.to_string(),
            words: format!(" {} ", words.join(" ")),
            reminder,
            last,
        }
    }

    /// Whether it has each of `parts` (whole words), one after another.
    fn says(&self, parts: &[&str]) -> bool {
        let mut rest = self.words.as_str();
        parts.iter().all(|part| {
            let Some(at) = rest.find(&format!(" {part} ")) else {
                return false;
            };
            rest = &rest[at + part.len() + 1..];
            true
        })
    }

    /// Whether it's a triggered ability from its start on ("When ...", "Until
    /// end of turn, whenever ..."), not an instruction that ends in one
    /// ("Sacrifice it at the beginning of ...").
    fn opens_with_trigger(&self) -> bool {
        let words = Sentence::new(&without_label(&self.text), false).words;
        [
            " when ",
            " at the beginning of ",
            " at end of combat ",
            " until end of turn when ",
            " until your next turn when ",
            " this turn when ",
            " if you do when ",
        ]
        .iter()
        .any(|opening| words.starts_with(opening))
    }
}

/// `text` without what stands before an ability's words: its cost, a
/// loyalty cost, a chapter, a bullet, a die roll's results.
fn without_label(text: &str) -> String {
    let mut rest = text.trim().trim_start_matches("• ");
    let mut quoted = false;
    let colon = rest.char_indices().find(|(at, c)| {
        quoted ^= *c == '"';
        *c == ':' && !quoted && rest[*at..].starts_with(": ")
    });
    if let Some((at, _)) = colon {
        rest = &rest[at + 2..];
    }
    for sep in [" — ", " | "] {
        if let Some((label, after)) = rest.split_once(sep)
            && label.chars().all(|c| "IVX0123456789, —–-+{P}".contains(c))
        {
            rest = after;
        }
    }
    capitalized(rest)
}

/// The sentences of `text`: a quoted ability belongs to the sentence that
/// quotes it, and reminder text is a sentence of its own.
fn sentences(text: &str) -> Vec<Sentence> {
    let mut out = vec![];
    for paragraph in text.lines().filter(|l| !l.trim().is_empty()) {
        let (mut start, mut depth, mut quoted, mut before) = (0, 0u32, false, ' ');
        let mut cuts = vec![];
        for (at, c) in paragraph.char_indices() {
            match c {
                '(' if !quoted => {
                    if depth == 0 && !paragraph[start..at].trim().is_empty() {
                        cuts.push((start, at));
                        start = at;
                    }
                    depth += 1;
                }
                ')' if !quoted => depth = depth.saturating_sub(1),
                '"' => quoted = !quoted,
                _ => {}
            }
            let ends = matches!(c, '.' | '!' | '?')
                || c == ')'
                || (c == '"' && matches!(before, '.' | '!' | '?'));
            let end = at + c.len_utf8();
            if ends && depth == 0 && !quoted && paragraph[end..].starts_with(' ') {
                cuts.push((start, end));
                start = end;
            }
            before = c;
        }
        cuts.push((start, paragraph.len()));
        let last = cuts.len() - 1;
        for (i, (from, to)) in cuts.into_iter().enumerate() {
            if !paragraph[from..to].trim().is_empty() {
                out.push(Sentence::new(&paragraph[from..to], i == last));
            }
        }
    }
    out
}

/// Words a sentence has, in order, with others between them.
type Wording = &'static [&'static str];

/// How rules text says when a delayed or reflexive triggered ability
/// triggers: several wordings at a time, the surest first.
fn wordings(when: &TriggersWhen) -> &'static [&'static [Wording]] {
    let at = match when {
        // Rule 603.12.
        TriggersWhen::Reflexive => {
            return &[
                &[
                    &["when you do"],
                    &["when they do"],
                    &["when he does"],
                    &["when she does"],
                    &["when it does"],
                    &["when that player does"],
                    &["when a player does"],
                ],
                &[&["when", "this way"]],
                &[&["when"]],
            ];
        }
        // Rule 106.6.
        TriggersWhen::ManaSpent => {
            return &[
                &[&["when", "that mana"], &["when", "this mana"]],
                &[&["mana", "spent"], &["spend", "mana"]],
            ];
        }
        TriggersWhen::Delayed(at) => at,
    };
    match at {
        DelayedAt::NextEndStep => &[
            &[&["at the beginning of the next end step"]],
            &[&["next end step"]],
            &[&["end step"], &["end of turn"]],
        ],
        DelayedAt::EndOfCombat => &[
            &[&["at end of combat"], &["next end of combat"]],
            &[&["end of", "combat"]],
        ],
        DelayedAt::NextUpkeep => &[&[&["next", "upkeep"]], &[&["upkeep"]]],
        DelayedAt::NextCleanup => &[&[&["cleanup step"]]],
        DelayedAt::LoseControl { .. } | DelayedAt::LoseControlOfSource => &[&[&["lose control"]]],
        DelayedAt::YouNextCast(_) => &[
            &[
                &["when", "next cast"],
                &["next", "you cast"],
                &["your next"],
            ],
            &[&["when", "cast"]],
        ],
        DelayedAt::TapsForManaThisTurn(_) => &[
            &[
                &["when", "for mana", "this turn"],
                &["this turn", "for mana"],
            ],
            &[&["when", "for mana"]],
            &[&["for mana"]],
        ],
        DelayedAt::LeavesBattlefield {
            to_graveyard,
            to_exile,
            elsewhere,
            ..
        } => match (to_graveyard, to_exile, elsewhere) {
            (_, _, true) | (false, false, false) => &[&[
                &["when", "leaves the battlefield"],
                &["if", "leaves the battlefield"],
            ]],
            // Rule 701.66a words it so, and "when that land dies or is put
            // into exile".
            (true, true, false) => &[&[&["when", "dies or is"]]],
            (true, false, false) => &[
                &[&["when", "dies this turn"]],
                &[
                    &["when", "dies"],
                    &["when", "die"],
                    &["when", "put into", "graveyard"],
                    &["when", "is destroyed"],
                    &["if", "dies"],
                    &["if", "put into", "graveyard"],
                ],
            ],
            (false, true, false) => &[&[&["when", "exiled"], &["when", "exile"]]],
        },
        DelayedAt::WheneverUntilYourNextTurn(_) => {
            &[&[&["until your next turn", "when"]], &[&["when"]]]
        }
        DelayedAt::WheneverUntilEndOfYourNextTurn(_) => &[
            &[&["until the end of your next turn", "when"]],
            &[&["when"]],
        ],
        DelayedAt::WheneverForRestOfGame(_) => &[
            &[&["rest of the game"]],
            &[&["when", "this way"]],
            &[&["when"], &["at the beginning of each"]],
        ],
        DelayedAt::WheneverForAsLongAs { .. } => &[
            &[&["for as long as"], &["when", "this combat"]],
            &[&["when"]],
        ],
        DelayedAt::WheneverThisTurn(_) => &[
            &[
                &["when", "this turn"],
                &["until end of turn when"],
                &["this turn", "when"],
            ],
            &[&["until end of turn", "when"]],
            &[&["when", "this way"]],
            &[&["when"], &["at the beginning of each"]],
        ],
        DelayedAt::EndStepOfYourNextTurn => &[&[&["your next turn"]], &[&["end step"]]],
        DelayedAt::EndStepOfExtraTurn(_) => &[&[&["end step"]]],
        DelayedAt::BeginningOfAddedCombat(_) => &[
            &[&["at the beginning of that combat"]],
            &[&["at the beginning of", "combat"]],
        ],
        DelayedAt::NextEndStepOf(_) => &[&[&["next end step"]], &[&["end step"]]],
        DelayedAt::StepOfYourNextTurn(_) => {
            &[&[&["at the beginning of", "next"]], &[&["your next"]]]
        }
        DelayedAt::StepOfNextTurnOf(..) => &[
            &[&["at the beginning of that turn's"]],
            &[&["at the beginning of", "next"]],
            &[&["next"]],
        ],
        DelayedAt::NextTime(_) => &[
            &[
                &["at the beginning of your next"],
                &["at the beginning of their next"],
                &["at the beginning of that player's next"],
                &["at the beginning of the next"],
            ],
            &[&["when", "next"], &["next time"]],
            &[&["at the beginning of", "next"], &["next"]],
            &[&["when", "this turn"]],
            &[&["when"]],
            &[&["at the beginning of"]],
        ],
    }
}

/// The sentences of `text` about the triggered ability that triggers `when`,
/// as printed. `ability`: `text` is an ability's, whose own trigger
/// condition or cost comes first. `targets`: that triggered ability has
/// targets of its own.
fn about(text: &str, when: &TriggersWhen, ability: bool, targets: bool) -> Option<String> {
    // What reminder text says is one more place to look.
    let all: Vec<Sentence> = sentences(text)
        .into_iter()
        .flat_map(|s| {
            if s.reminder {
                sentences(s.text.trim_start_matches('(').trim_end_matches(')'))
                    .into_iter()
                    .map(|inner| Sentence {
                        reminder: true,
                        ..inner
                    })
                    .collect()
            } else {
                vec![s]
            }
        })
        .collect();
    let of_creator = ability && all.len() > 1 && all[0].opens_with_trigger();
    let found = wordings(when).iter().find_map(|ways| {
        let says = |s: &Sentence| ways.iter().any(|way| s.says(way));
        let mut found: Vec<usize> = (0..all.len()).filter(|i| says(&all[*i])).collect();
        if of_creator && found.len() > 1 {
            found.retain(|i| *i > 0);
        }
        // Printed words before reminder text, which may be another's.
        if found.iter().any(|i| !all[*i].reminder) {
            found.retain(|i| !all[*i].reminder);
        }
        (!found.is_empty()).then_some(found)
    })?;
    let mut said: Vec<String> = vec![];
    for i in found {
        let mut one = without_label(&all[i].text);
        // The rest of the paragraph goes on about it when the ability opens
        // the sentence.
        if all[i].opens_with_trigger() && !all[i].last {
            for next in &all[i + 1..] {
                let anothers = next.opens_with_trigger()
                    || next.words.starts_with(" activate ")
                    || (next.words.contains(" target ") && !targets && !next.reminder);
                if anothers {
                    break;
                }
                if !next.reminder {
                    one.push(' ');
                    one.push_str(&next.text);
                }
                if next.last {
                    break;
                }
            }
        }
        if !said.contains(&one) {
            said.push(one);
        }
    }
    Some(said.join(" "))
}

/// The Oracle text of the card `origin` is of, the face it was first.
fn faces(origin: &EffectOrigin) -> Vec<&'static str> {
    let Some(id) = &origin.oracle_id else {
        return vec![];
    };
    faces_of(id, &origin.name)
}

/// The Oracle text of the card `id`, each face's or part's by itself: that
/// of the one named `name` first.
fn faces_of(id: &OracleId, name: &str) -> Vec<&'static str> {
    let Some(text) = crate::registry::oracle_text(id) else {
        return vec![];
    };
    let mut faces: Vec<&str> = text.split("\n//\n").collect();
    let front = crate::registry::card(id).is_none_or(|card| card.name == name);
    if faces.len() > 1 && !front {
        faces.swap(0, 1);
    }
    faces
}

/// The printed words of a triggered ability that a spell or ability created
/// (rules 603.7, 603.12, 106.6): its creator's sentences about it.
fn printed_by(by: &CreatedBy, targets: bool) -> Option<String> {
    let origin = &by.origin;
    let own = origin.text.as_deref();
    own.and_then(|text| about(text, &by.when, true, targets))
        .or_else(|| {
            faces(origin)
                .into_iter()
                .find_map(|face| about(face, &by.when, false, targets))
        })
}

/// The printed words that make the emblem `origin` made (rule 114.1): the
/// text of the ability that did, unless that made it by the way (as the
/// permanent transformed, 701.27i), else what its card says of an emblem.
pub(crate) fn emblem(origin: &EffectOrigin) -> Option<String> {
    if i18n::wordless() {
        return Some(String::new());
    }
    let makes = |text: &str| text.contains(" emblem ");
    let own = origin.text.clone().filter(|text| makes(text));
    let text = own.or_else(|| {
        faces(origin).into_iter().find_map(|face| {
            let mut said = sentences(face).into_iter().filter(|s| makes(&s.text));
            said.next().map(|s| without_label(&s.text))
        })
    })?;
    Some(i18n::card_text(&text))
}

/// The words of a triggered ability that a spell or ability created,
/// `targets` whether it has targets of its own: its creator's, or those of
/// the keyword that makes it, where the card doesn't spell that out. `None`
/// if there are none.
pub fn created_ability_text(by: &CreatedBy, targets: bool) -> Option<String> {
    if let Some(text) = printed_by(by, targets) {
        return Some(i18n::card_text(&text));
    }
    // Rule 701.66a.
    let earthbends = matches!(
        by.when,
        TriggersWhen::Delayed(DelayedAt::LeavesBattlefield {
            to_graveyard: true,
            to_exile: true,
            elsewhere: false,
            ..
        })
    );
    earthbends.then(|| tr!("printed-earthbend-return"))
}

/// The words of an ability on the stack or about to go on it: its own text,
/// or its creator's about it. `None` if it has neither.
pub(crate) fn ability(text: Option<&str>, by: Option<&CreatedBy>, targets: bool) -> Option<String> {
    if i18n::wordless() {
        return Some(String::new());
    }
    match text {
        Some(text) => Some(i18n::card_text(text)),
        None => created_ability_text(by?, targets),
    }
}

/// The words of a delayed triggered ability that hasn't triggered yet.
pub(crate) fn waiting(d: &DelayedTrigger) -> Option<String> {
    if i18n::wordless() {
        return Some(String::new());
    }
    let origin = d.origin.clone()?;
    let when = TriggersWhen::Delayed(d.at.clone());
    created_ability_text(&CreatedBy { origin, when }, !d.target_specs.is_empty())
}

/// The text of the card of the object `id`, as it's written, where the words
/// for its ability `a` (`describe::describe_ability`) say less than that.
pub(crate) fn instead_of_words(
    state: &GameState,
    id: ObjectId,
    a: &Ability,
) -> Option<&'static str> {
    if i18n::wordless() || describe::in_full(|| describe::describe_ability(a)).is_some() {
        return None;
    }
    let card = &state.object(id)?.card;
    let text = faces_of(card.oracle_id.as_ref()?, &card.name);
    text.first().copied().filter(|_| card.abilities.contains(a))
}

/// A mana ability's line of its card's oracle text, which its definition
/// doesn't carry: the card's lines that are mana abilities, in order, are
/// its mana abilities without a text of their own. `None` when it isn't the
/// card's own ability, or the lines and the abilities don't pair up.
pub(crate) fn mana_ability(state: &GameState, id: ObjectId, index: usize) -> Option<String> {
    if i18n::wordless() {
        return None;
    }
    if crate::layers::given_by_itself(state, id, index) {
        // The one mana ability at a station symbol.
        let card = &state.object(id)?.card;
        let mut lines = face_text(card)?.lines().filter_map(at_station_symbol);
        let line = lines.next()?;
        return match lines.next() {
            None => mana_ability_line(line).map(str::to_string),
            Some(_) => None,
        };
    }
    let (card, own) = crate::layers::printed_on(state, id, index)?;
    let without_text = |a: &Ability| match a {
        Ability::Activated(x) if x.mana_ability && x.text.is_none() => {
            Some(x.costs.contains(&Cost::Tap))
        }
        _ => None,
    };
    without_text(card.abilities.get(own)?)?;
    let lines: Vec<&str> = face_text(&card)?
        .lines()
        .filter(|line| at_station_symbol(line).is_none())
        .filter_map(mana_ability_line)
        .filter(|line| {
            !card
                .abilities
                .iter()
                .any(|a| english_text(a) == Some(*line))
        })
        .collect();
    let abilities: Vec<(usize, bool)> = card
        .abilities
        .iter()
        .enumerate()
        .filter_map(|(i, a)| Some((i, without_text(a)?)))
        .collect();
    let taps = |line: &str| {
        line.split_once(": ")
            .is_some_and(|(cost, _)| cost.contains("{T}"))
    };
    let paired = lines.len() == abilities.len()
        && std::iter::zip(&lines, &abilities).all(|(line, (_, tap))| taps(line) == *tap);
    let nth = abilities.iter().position(|(i, _)| *i == own)?;
    paired.then(|| lines[nth].to_string())
}

/// The oracle text of the face of its card that `card` is.
fn face_text(card: &CardDefinition) -> Option<&'static str> {
    faces_of(card.oracle_id.as_ref()?, &card.name)
        .first()
        .copied()
}

/// What a line of a card's oracle text gives it at a station symbol
/// ("12+ | {G}, {T}: Add {G} for each creature you control.", 722.2).
fn at_station_symbol(line: &str) -> Option<&str> {
    let (symbol, given) = line.split_once(" | ")?;
    let charge = symbol.strip_suffix('+')?;
    charge.parse::<u32>().is_ok().then_some(given)
}

/// `line` of a card's oracle text when it's a mana ability ("[Cost]: Add
/// [mana].", or "[Cost]: Double the amount of ... mana you have."), out of
/// its parentheses if it's all reminder text ("({T}: Add {W} or {U}.)",
/// 305.6).
fn mana_ability_line(line: &str) -> Option<&str> {
    let line = line.trim();
    let line = line
        .strip_prefix('(')
        .and_then(|l| l.strip_suffix(')'))
        .unwrap_or(line);
    // Not an ability it gives something else, which is in quotes.
    let own = line.split('"').next().unwrap_or(line);
    let (_, effect) = own.split_once(": ")?;
    let effect = without_reminder(effect).to_lowercase();
    let words: Vec<&str> = effect.split(|c: char| !c.is_alphanumeric()).collect();
    let says = |word: &str| words.contains(&word);
    (says("add") || says("adds") || says("double") && says("mana")).then_some(line)
}

/// One "target" of a text that has something chosen (rule 115.3).
pub(super) struct Said {
    /// The sentence it's in.
    pub text: String,
    /// Which one of that sentence it is, from 1, when that has several.
    pub place: Option<usize>,
    /// How many it asks for, when it says a number: "up to two target
    /// creatures".
    pub count: usize,
    /// The word after it, singular ("creature"); empty after "any target".
    what: String,
}

impl Said {
    /// Whether what it asks for may be `what` ("creature you control").
    pub fn may_be(&self, what: &str) -> bool {
        let words = Sentence::new(what, false).words;
        words.split_whitespace().any(|w| singular(w) == self.what)
    }
}

fn singular(word: &str) -> &str {
    word.strip_suffix('s').unwrap_or(word)
}

/// Every "target" of `texts` that has something chosen, in order.
pub(super) fn targets_said(texts: &[String]) -> Vec<Said> {
    let mut out = vec![];
    for sentence in texts.iter().flat_map(|text| sentences(text)) {
        if sentence.reminder {
            continue;
        }
        let words: Vec<&str> = sentence.words.split_whitespace().collect();
        let word = |i: Option<usize>| i.and_then(|i| words.get(i)).copied().unwrap_or_default();
        let chosen: Vec<usize> = (0..words.len())
            .filter(|i| {
                matches!(words[*i], "target" | "targets")
                    // One that's a target already, or a word about them.
                    && !matches!(
                        word(i.checked_sub(1)),
                        "that" | "the" | "each" | "those" | "a" | "new" | "single"
                    )
            })
            .collect();
        for (n, &i) in chosen.iter().enumerate() {
            let before = (0..i).rev().find(|j| !matches!(words[*j], "other"));
            let count = match word(before) {
                "two" => 2,
                "three" => 3,
                "four" => 4,
                "five" => 5,
                _ => 1,
            };
            let any = matches!(word(i.checked_sub(1)), "any") || word(before) == "any";
            let after = if any { "" } else { word(Some(i + 1)) };
            out.push(Said {
                text: without_label(sentence.text.trim_start_matches("+ ")),
                place: (chosen.len() > 1).then_some(n + 1),
                count,
                what: singular(after).to_string(),
            });
        }
    }
    out
}

/// The spell or ability whose instructions ask the pending decision (rule
/// 608.2).
pub(crate) fn what_asks(state: &GameState) -> Option<Cow<'_, Resolving>> {
    if let Some(asks) = &state.asked_by {
        return Some(Cow::Borrowed(asks));
    }
    let paused = state.paused_resolution.as_ref()?;
    Some(Cow::Owned(resolving(&paused.ctx)))
}

/// The printed words of `asks`, as they're written: an ability's, or a
/// spell's card's.
pub(crate) fn words_of(state: &GameState, asks: &Resolving) -> Option<String> {
    if let Some(text) = &asks.text {
        return Some(text.clone());
    }
    if let Some(by) = &asks.created_by {
        return printed_by(by, !asks.targets.is_empty());
    }
    if !asks.spell {
        return None;
    }
    card_words(state, asks.source)
}

/// The printed words of the card of the object `id` (as it is or last
/// existed), unless it's face down (rule 708.2).
pub(crate) fn card_words(state: &GameState, id: ObjectId) -> Option<String> {
    let object = state
        .object(id)
        .or_else(|| state.last_known.get(&id).map(|o| &**o))
        .filter(|o| !o.face_down)?;
    let text = faces_of(object.card.oracle_id.as_ref()?, &object.card.name);
    text.first().map(|t| t.to_string())
}

/// The printed words of what asks the pending choice: what's resolving, or
/// the card whose replacement effect is followed (rule 614.1a).
fn asking(state: &GameState) -> Option<String> {
    if let Some(Decision::ReplacementEffectChoice { source, .. }) = &state.pending {
        return card_words(state, *source);
    }
    words_of(state, &*what_asks(state)?)
}

/// What "you may" asks (rules 603.5 / 608.2d): from the ability's own text
/// (`describe::optional_description`), else `effect` in words, or, where
/// those say less than the card does, in the card's.
pub(crate) fn optional(state: &GameState, text: Option<&str>, effect: &Effect) -> String {
    if i18n::wordless() {
        return String::new();
    }
    if let Some(text) = text {
        return optional_description(text);
    }
    let created = what_asks(state).is_some_and(|asks| asks.created_by.is_some());
    let words = || describe::in_full(|| short(effect));
    let printed = || asking(state).map(|text| i18n::card_text(&offer(&text)));
    match created {
        true => printed().or_else(words),
        false => words().or_else(printed),
    }
    .unwrap_or_else(|| short(effect))
}

/// What `text` says one may do: after its one "may", the sentences that say
/// "may", or, when none does, all of it.
fn offer(text: &str) -> String {
    may_clause(text).unwrap_or_else(|| {
        let offers: Vec<String> = sentences(text)
            .into_iter()
            .filter(|s| !s.reminder && s.says(&["may"]))
            .map(|s| s.text)
            .collect();
        match offers.is_empty() {
            true => text.to_string(),
            false => offers.join(" "),
        }
    })
}

/// A cost a resolving spell or ability asks (rules 118.12 / 118.12a), in
/// words.
pub(crate) fn cost(state: &GameState, cost: &ResolutionCost) -> String {
    describe_resolution_cost(cost, &|effect| performed(state, effect))
}

/// What's done as part of such a cost (rule 118.1), in words, or, where
/// those say less than the card does, in the card's: "Sacrifice it unless
/// you [return a land you control to its owner's hand]."
pub(crate) fn performed(state: &GameState, effect: &Effect) -> String {
    describe::in_full(|| describe_effect(effect))
        .or_else(|| {
            let text = asking(state)?;
            let words = asked_cost(&text).unwrap_or_else(|| offer(&text));
            Some(i18n::card_text(&words))
        })
        .unwrap_or_else(|| describe_effect(effect))
}

/// The action `text` has as a cost: what follows "unless", or the cost of a
/// cumulative upkeep (rule 702.24a).
fn asked_cost(text: &str) -> Option<String> {
    let rest = match text.split_once("umulative upkeep—") {
        Some((_, cost)) => cost,
        None => {
            let (_, rest) = text.split_once(" unless ")?;
            rest.strip_prefix("you ").unwrap_or(rest)
        }
    };
    let end = [".", " (", "\n"]
        .iter()
        .filter_map(|e| rest.find(e))
        .min()
        .unwrap_or(rest.len());
    Some(capitalized(rest[..end].trim()))
}
