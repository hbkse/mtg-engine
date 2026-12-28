//! The stack as a client shows it (`stack_view`): each spell and ability
//! on it (rule 405), with its source's card for an image, its name and
//! text, and what it targets, in words. The state
//! itself keeps the names and texts in English (`StackEntry::text`,
//! `StackSource::Ability::source_name`); a client reads them from here.
//!
//! Every word is a message of the catalog (`i18n`, `en/view.ftl`), or a
//! card's own (`i18n::card_name`, `i18n::card_text`).

use super::describe::{about_it, short};
use super::printed;
use super::view::{object_name, player_words};
use crate::card::OracleId;
use crate::i18n::{self, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::ring;
use crate::stack::{StackEntry, StackSource};
use crate::state::{Decision, EffectChoice, GameState, PendingTrigger, Roles};
use crate::target::Target;
use crate::zone::Zone;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a `StackItemView` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum StackItemKind {
    /// Rule 112.1: a spell (or a copy of one, 707.10).
    Spell,
    /// Rule 602.1: an activated ability.
    ActivatedAbility,
    /// Rule 603.1: a triggered ability.
    TriggeredAbility,
}

/// One target of a spell or ability on the stack (rule 115.1), with its
/// name in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StackTargetView {
    pub target: Target,
    /// The object's name (what it is, when it's
    /// face down), or the player in words ("you", "your opponent", a
    /// name).
    pub label: String,
}

/// A spell or ability on the stack, as a client shows it (`stack_view`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StackItemView {
    /// Its place on the stack, its index in `GameState::stack`: 0 is the
    /// bottom, and the highest resolves first (rule 405.5).
    pub index: usize,
    pub kind: StackItemKind,
    /// The object it is (rule 113.2 / 405.1): a spell's card, an ability's
    /// own id (`StackEntry::ability_id`, what "counter target ability"
    /// targets); `None` for an ability without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectId>,
    pub controller: PlayerId,
    /// The spell, or the ability's source (it may have left its zone since,
    /// rule 113.7a); `None` for an ability with no source (rule 702.179d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectId>,
    /// The source's card, for an image and hover (the display data's
    /// oracle id); `None` for a token without one, or while it's face down
    /// (rule 708.2: hidden).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<OracleId>,
    /// The source's name (what it is, when it's
    /// face down); `None` for an ability with no source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// A short title: the spell's name ("Copy of X" for a copy), "Ability
    /// of X", "Triggered ability of X".
    pub label: String,
    /// What the ability does: its printed text (a delayed or reflexive
    /// triggered ability's is in the text that created it), else the effect
    /// in words. `None` for a spell, whose text is its
    /// card's (the display data, by `card`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Rule 707.10: a copy of a spell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy: bool,
    /// The chosen targets (rule 601.2c), in order; an optional one left
    /// unchosen isn't listed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<StackTargetView>,
    /// What else the event was about that a triggered ability triggered on
    /// (rule 603.2), the "it" or "that creature" of its text: what tells
    /// apart the abilities of one permanent that trigger at the same time.
    /// Not its source, and only an object both players have seen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<StackTargetView>,
}

/// The card of the object `id` (as it is or last existed), unless it's
/// face down (rule 708.2: hidden): an emblem's is the card it's shown as, or the one that made it.
pub(super) fn card_of(state: &GameState, id: ObjectId) -> Option<OracleId> {
    state
        .object(id)
        .or_else(|| state.last_known.get(&id).map(|o| &**o))
        .filter(|o| !o.face_down)
        .and_then(|o| match &o.card.oracle_id {
            None if o.zone == Zone::Command && ring::is_the_ring(o) => Some(ring::THE_RING_CARD),
            None if o.zone == Zone::Command => o.origin.as_ref()?.oracle_id.clone(),
            card => card.clone(),
        })
}

/// Whether the state knows the object `id`, as it is or as it last existed.
fn known(state: &GameState, id: ObjectId) -> bool {
    state.object(id).is_some() || state.last_known.contains_key(&id)
}

/// Each chosen target with its name.
fn targets_in_words<'a>(
    state: &GameState,
    viewer: Option<PlayerId>,
    targets: impl Iterator<Item = &'a Target>,
) -> Vec<StackTargetView> {
    targets
        .filter_map(|t| {
            let label = match t {
                Target::Object(id) => object_name(state, *id),
                Target::Player(p) => player_words(state, viewer, *p),
                Target::Unchosen => return None,
            };
            Some(StackTargetView { target: *t, label })
        })
        .collect()
}

/// Whether both players know the object `id` (rule 400.2): it's in a public
/// zone, exile left out (406.3: a card there may be face down), or was a
/// permanent when it last existed.
fn seen_by_both(state: &GameState, id: ObjectId) -> bool {
    match state.object(id) {
        Some(o) => matches!(o.zone, Zone::Battlefield | Zone::Stack | Zone::Graveyard(_)),
        None => state
            .last_known
            .get(&id)
            .is_some_and(|o| o.zone == Zone::Battlefield),
    }
}

/// What the event of a triggered ability of `source` was about, besides that
/// source and its `targets`.
fn event_in_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    roles: &Roles,
    source: ObjectId,
    targets: &[Target],
) -> Vec<StackTargetView> {
    let objects = [roles.object, roles.other].into_iter().flatten();
    let shown: Vec<Target> = objects
        .filter(|t| match t {
            Target::Object(id) => *id != source && seen_by_both(state, *id) && !targets.contains(t),
            _ => false,
        })
        .collect();
    targets_in_words(state, viewer, shown.iter())
}

/// The spell `id`, `index` its place on the stack.
fn spell(
    state: &GameState,
    index: usize,
    controller: PlayerId,
    id: ObjectId,
    targets: Vec<StackTargetView>,
) -> StackItemView {
    let name = object_name(state, id);
    let copy = state.object(id).is_some_and(|o| o.is_copy);
    StackItemView {
        index,
        kind: StackItemKind::Spell,
        object: Some(id),
        controller,
        source: Some(id),
        card: card_of(state, id),
        source_name: Some(name.clone()),
        label: if copy {
            tr!("view-stack-spell-copy", name = name)
        } else {
            tr!("view-stack-spell", name = name)
        },
        text: None,
        copy,
        targets,
        about: vec![],
    }
}

/// What's shown of an activated or triggered ability.
struct AbilityShown<'a> {
    triggered: bool,
    object: Option<ObjectId>,
    controller: PlayerId,
    source: ObjectId,
    source_name: &'a str,
    text: Option<String>,
    about: Vec<StackTargetView>,
}

/// The short title of an ability of `source` (its name), `None` for one with
/// no source.
fn ability_of(source: Option<String>, triggered: bool) -> String {
    match (source, triggered) {
        (Some(n), false) => tr!("view-stack-activated", source = n),
        (Some(n), true) => tr!("view-stack-triggered", source = n),
        (None, _) => tr!("view-stack-ability"),
    }
}

/// The short title of the ability `e` on the stack.
pub(super) fn ability_label(state: &GameState, e: &StackEntry) -> String {
    let source = match &e.source {
        StackSource::Ability {
            source,
            source_name,
            ..
        } => source_label(state, *source, source_name),
        StackSource::Spell(_) => None,
    };
    ability_of(source, e.triggered)
}

/// The name of an ability's `source`, once called `name`: `None` for no
/// source.
fn source_label(state: &GameState, source: ObjectId, name: &str) -> Option<String> {
    (source != ObjectId::NONE).then(|| {
        if known(state, source) {
            object_name(state, source)
        } else {
            i18n::card_name(name)
        }
    })
}

impl AbilityShown<'_> {
    /// `index`: its place on the stack.
    fn view(self, state: &GameState, index: usize, targets: Vec<StackTargetView>) -> StackItemView {
        let has_source = self.source != ObjectId::NONE;
        let name = source_label(state, self.source, self.source_name);
        let label = ability_of(name.clone(), self.triggered);
        StackItemView {
            index,
            kind: if self.triggered {
                StackItemKind::TriggeredAbility
            } else {
                StackItemKind::ActivatedAbility
            },
            object: self.object,
            controller: self.controller,
            source: has_source.then_some(self.source),
            card: has_source.then(|| card_of(state, self.source)).flatten(),
            source_name: name,
            label,
            text: self.text,
            copy: false,
            targets,
            about: self.about,
        }
    }
}

fn item(
    state: &GameState,
    viewer: Option<PlayerId>,
    index: usize,
    e: &StackEntry,
) -> StackItemView {
    let targets = targets_in_words(state, viewer, e.targets.iter());
    match &e.source {
        StackSource::Spell(id) => spell(state, index, e.controller, *id, targets),
        StackSource::Ability {
            source,
            source_name,
            effect,
        } => AbilityShown {
            triggered: e.triggered,
            object: e.ability_id,
            controller: e.controller,
            source: *source,
            source_name,
            text: Some(
                printed::ability(
                    e.text.as_deref(),
                    e.created_by.as_deref(),
                    !e.target_specs.is_empty(),
                )
                .unwrap_or_else(|| about_it(!e.target_specs.is_empty(), || short(effect))),
            ),
            about: event_in_words(state, viewer, &e.roles, *source, &e.targets),
        }
        .view(state, index, targets),
    }
}

/// The stack, bottom first (the last item resolves first, rule 405.5): each
/// spell and ability with what a client shows of it, its words about
/// players for `viewer` (whose words "you" are).
pub fn stack_view(state: &GameState, viewer: Option<PlayerId>) -> Vec<StackItemView> {
    state
        .stack
        .iter()
        .enumerate()
        .map(|(i, e)| item(state, viewer, i, e))
        .collect()
}

/// The spell or ability that asks the pending decision, when that's not one
/// on the stack: the triggered ability being put there (rule 603.3), its
/// modes or targets to choose, or what's resolving and has left it (608.2n).
/// It's shown on top of the stack.
pub(super) fn asking(state: &GameState, viewer: Option<PlayerId>) -> Option<StackItemView> {
    let index = state.stack.len();
    match state.pending.as_ref()? {
        Decision::TriggerTargets { spell: None, .. } | Decision::TriggerMode { .. } => {
            let t = state.pending_triggers.first()?;
            let shown = AbilityShown {
                triggered: true,
                object: None,
                controller: t.controller,
                source: t.source,
                source_name: &t.source_name,
                text: Some(trigger_text(t)),
                about: event_in_words(state, viewer, &t.roles(), t.source, &[]),
            };
            Some(shown.view(state, index, vec![]))
        }
        // Rule 614.1a: a static ability's replacement effect asks, and nothing
        // is resolving on its account.
        Decision::EffectChoice {
            player,
            choice: EffectChoice::ApplyReplacement { source, .. },
        } => {
            let shown = AbilityShown {
                triggered: false,
                object: None,
                controller: *player,
                source: *source,
                source_name: &state.name_of(*source),
                text: printed::card_words(state, *source).map(|text| i18n::card_text(&text)),
                about: vec![],
            };
            Some(shown.view(state, index, vec![]))
        }
        Decision::EffectChoice { .. } | Decision::DiceRolled { .. } => {
            let asks = printed::what_asks(state)?;
            let targets = targets_in_words(state, viewer, asks.targets.iter());
            if asks.spell {
                return Some(spell(state, index, asks.controller, asks.source, targets));
            }
            let shown = AbilityShown {
                triggered: asks.triggered,
                object: None,
                controller: asks.controller,
                source: asks.source,
                source_name: &state.name_of(asks.source),
                text: printed::words_of(state, &asks)
                    .or_else(|| printed::card_words(state, asks.source))
                    .map(|text| i18n::card_text(&text)),
                about: vec![],
            };
            Some(shown.view(state, index, targets))
        }
        _ => None,
    }
}

/// What a triggered ability about to go on the stack does.
pub(super) fn trigger_text(t: &PendingTrigger) -> String {
    printed::ability(
        t.text.as_deref(),
        t.created_by.as_deref(),
        !t.targets.is_empty(),
    )
    .unwrap_or_else(|| about_it(!t.targets.is_empty(), || short(&t.effect)))
}
