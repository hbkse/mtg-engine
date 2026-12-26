//! The stack as a client shows it (`stack_view`): each spell and ability
//! on it (rule 405), with its source's card for an image, its name and
//! text, and what it targets, in words. The state
//! itself keeps the names and texts in English (`StackEntry::text`,
//! `StackSource::Ability::source_name`); a client reads them from here.
//!
//! Every word is a message of the catalog (`i18n`, `en/view.ftl`), or a
//! card's own (`i18n::card_name`, `i18n::card_text`).

use super::describe::short;
use super::view::{object_name, player_words};
use crate::card::OracleId;
use crate::i18n::{self, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::ring;
use crate::stack::{StackEntry, StackSource};
use crate::state::GameState;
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
    /// What the ability does: its printed text,
    /// else the effect in words. `None` for a spell, whose text is its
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
}

/// The card of the object `id` (as it is or last existed), unless it's
/// face down: an emblem's is the card it's shown as, or the one that made it.
fn card_of(state: &GameState, id: ObjectId) -> Option<OracleId> {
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

fn item(
    state: &GameState,
    viewer: Option<PlayerId>,
    index: usize,
    e: &StackEntry,
) -> StackItemView {
    let targets = e
        .targets
        .iter()
        .filter_map(|t| {
            let label = match t {
                Target::Object(id) => object_name(state, *id),
                Target::Player(p) => player_words(state, viewer, *p),
                Target::Unchosen => return None,
            };
            Some(StackTargetView { target: *t, label })
        })
        .collect();
    match &e.source {
        StackSource::Spell(id) => {
            let name = object_name(state, *id);
            let copy = state.object(*id).is_some_and(|o| o.is_copy);
            StackItemView {
                index,
                kind: StackItemKind::Spell,
                object: Some(*id),
                controller: e.controller,
                source: Some(*id),
                card: card_of(state, *id),
                source_name: Some(name.clone()),
                label: if copy {
                    tr!("view-stack-spell-copy", name = name)
                } else {
                    tr!("view-stack-spell", name = name)
                },
                text: None,
                copy,
                targets,
            }
        }
        StackSource::Ability {
            source,
            source_name,
            effect,
        } => {
            let has_source = *source != ObjectId::NONE;
            let name = has_source.then(|| {
                if known(state, *source) {
                    object_name(state, *source)
                } else {
                    i18n::card_name(source_name)
                }
            });
            let label = match (&name, e.triggered) {
                (Some(n), false) => tr!("view-stack-activated", source = n.clone()),
                (Some(n), true) => tr!("view-stack-triggered", source = n.clone()),
                (None, _) => tr!("view-stack-ability"),
            };
            StackItemView {
                index,
                kind: if e.triggered {
                    StackItemKind::TriggeredAbility
                } else {
                    StackItemKind::ActivatedAbility
                },
                object: e.ability_id,
                controller: e.controller,
                source: has_source.then_some(*source),
                card: has_source.then(|| card_of(state, *source)).flatten(),
                source_name: name,
                label,
                text: Some(match &e.text {
                    Some(text) => i18n::card_text(text),
                    None => short(effect),
                }),
                copy: false,
                targets,
            }
        }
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
