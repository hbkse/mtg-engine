//! Meld (rules 701.42 and 713.1): two meld cards, each with a front face,
//! put onto the battlefield together as one permanent with their combined
//! back face.
//!
//! How it's built:
//! - 713.1: each front face names its counterpart and the combined back
//!   face they meld into (`CardDefinition::melds_with`, `Meld::Front`). The
//!   combined back face is a definition of its own in the card store, under
//!   its own oracle id (`CardDefinition::meld_back_face`, `Meld::BackFace`).
//!   713.1b: it's used only for the characteristics of the melded permanent
//!   its pair becomes: it has no mana cost, can't be cast and isn't in any
//!   other zone (`registry::deck` and `Scenario` refuse it, except
//!   `Scenario` on the battlefield, where it's placed as a melded permanent
//!   of its two cards).
//! - 701.42a / 713.1a / 713.6: "exile them, then meld them" is
//!   `Effect::Meld`: the source and its partner are exiled, then put onto
//!   the battlefield as one permanent, the combined back face up. That
//!   object's `card` is the back face and `GameObject::melded` holds the two
//!   cards that represent it. 701.42b-c: two objects that aren't the two
//!   cards of one meld pair (a token, a card that isn't a meld card, the
//!   cards of different pairs) aren't melded: they stay in exile.
//! - 713.5c / 202.3c: the melded permanent has only the back face's
//!   characteristics, and its mana value is the sum of its front faces'
//!   (the layer system computes it, `Meld::Melded`, and only for the melded
//!   permanent itself: its copiable values are the back face alone, so a copy
//!   of it has mana value 0).
//! - 713.8: when it leaves the battlefield, one permanent leaves and both
//!   cards are put into the new zone, each a new object (400.7;
//!   `zones::move_object`). 713.8d: the move is one event, so whatever
//!   replacement applies to it sends both cards. The second card's arrival is
//!   a `GameEvent::ZoneChange` marked `melded_card`: a card put into that
//!   zone, not a permanent leaving the battlefield (713.8e: the melded
//!   permanent counts as one object that moved, and as two cards). 713.8c:
//!   an instruction that finds the object it moved finds both cards
//!   (`with_other_melded_cards`). 713.8a: put into a library on top or on
//!   the bottom, its owner orders the two (`EffectChoice::OrderCards`).
//! - 713.1c: meld cards aren't transforming double-faced cards, so
//!   transforming them does nothing (`CardDefinition::turned_over` is
//!   `None`); 713.5 / 713.5a-b: a meld card's front face has its own
//!   characteristics, and on the stack, as anywhere but in its melded
//!   permanent, a meld card is its front face.
//! - 201.4e / 713.9: a player choosing a card name may name a combined
//!   back face (`registry::card_name` finds it like any card).

use crate::card::{CardDefinition, Meld, OracleId};
use crate::effect::{Effect, Objects, PlayerRef};
use crate::engine::zones;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::registry;
use crate::state::GameState;
use crate::target::ObjectFilter;
use crate::zone::Zone;
use std::sync::Arc;

impl CardDefinition {
    /// Rule 713.1: this is the front face of a meld card that melds with
    /// the card `partner` into the combined back face `melds_into`.
    pub fn melds_with(mut self, partner: OracleId, melds_into: OracleId) -> Self {
        self.meld = Some(Box::new(Meld::Front {
            partner,
            melds_into,
        }));
        self
    }

    /// Rules 713.1a-b: this is the combined back face of the meld pair
    /// `fronts`, with no mana cost of its own (its colors come from its
    /// color indicator, 204.2).
    pub fn meld_back_face(mut self, fronts: [OracleId; 2]) -> Self {
        self.mana_cost = None;
        self.meld = Some(Box::new(Meld::BackFace { fronts }));
        self
    }

    /// Rule 713.1b: the combined back face of a meld pair, which exists
    /// only as a melded permanent.
    pub fn is_meld_back_face(&self) -> bool {
        matches!(self.meld.as_deref(), Some(Meld::BackFace { .. }))
    }
}

impl Effect {
    /// "Exile [this] and [a `partner`], then meld them into [its combined
    /// back face]" (rules 701.42a, 713.1a): its controller chooses one
    /// `partner` (when there are several) to meld with the source.
    pub fn meld_with(partner: ObjectFilter) -> Effect {
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, partner, 1).named("chosen"),
            Effect::Meld {
                partner: Objects::named("chosen"),
                tapped: false,
            },
        ])
    }

    /// The same, and the melded permanent "enters tapped and attacking"
    /// (rules 701.42a, 508.4).
    pub fn meld_with_tapped_and_attacking(partner: ObjectFilter) -> Effect {
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, partner, 1).named("chosen"),
            Effect::Meld {
                partner: Objects::named("chosen"),
                tapped: true,
            }
            .named("melded"),
            Effect::PutIntoCombatAttacking(Objects::named("melded")),
        ])
    }
}

/// Rule 701.42b: the combined back face `a` and `b` meld into, if they're
/// the two cards of one meld pair (not tokens, each the other's partner).
fn meld_result(a: &CardDefinition, b: &CardDefinition) -> Option<OracleId> {
    if a.is_token || b.is_token {
        return None;
    }
    let (
        Some(Meld::Front {
            partner: pa,
            melds_into: ia,
        }),
        Some(Meld::Front {
            partner: pb,
            melds_into: ib,
        }),
    ) = (a.meld.as_deref(), b.meld.as_deref())
    else {
        return None;
    };
    (b.oracle_id.as_ref() == Some(pa) && a.oracle_id.as_ref() == Some(pb) && ia == ib)
        .then(|| ia.clone())
}

/// Rules 701.42a / 713.1a: exiles `this` and `partner` (each from the
/// battlefield), then melds them: puts them onto the battlefield under
/// `controller`'s control as one permanent with their combined back face
/// up (713.6), tapped if `tapped`. Rule 701.42c: cards that can't be
/// melded stay in exile. Returns the melded permanent.
pub(crate) fn meld(
    s: &mut GameState,
    this: ObjectId,
    partner: ObjectId,
    controller: PlayerId,
    tapped: bool,
) -> Option<ObjectId> {
    if this == partner {
        return None;
    }
    let mut exiled = vec![];
    for id in [this, partner] {
        if s.object(id).is_some_and(|o| o.is_on_battlefield()) {
            s.log(msg!("log-exiled", card = s.name_arg(id)));
            exiled.extend(zones::move_object(s, id, Zone::Exile));
        }
    }
    let [a, b] = exiled[..] else {
        return None;
    };
    let in_exile = |id| s.object(id).filter(|o| o.zone == Zone::Exile);
    let (Some(obj_a), Some(obj_b)) = (in_exile(a), in_exile(b)) else {
        return None;
    };
    let (card_a, card_b) = (obj_a.card.clone(), obj_b.card.clone());
    // The combined back face's definition comes from the game's card table.
    let back = meld_result(&card_a, &card_b).and_then(|id| s.definition(&id));
    let Some(back) = back.map(|b| (*b).clone()) else {
        s.log(msg!(
            "log-cant-meld",
            first = Arg::name(card_a.name.clone()),
            second = Arg::name(card_b.name.clone())
        ));
        return None;
    };
    let back = with_printing_of(back, &card_a);
    // Rule 713.6: the two cards enter as one permanent: the second card
    // joins the first (it's no longer an object of its own).
    let second = s.objects.remove(&b)?;
    zones::remove_from_zone_list(s, b, Zone::Exile);
    if let Some(o) = s.object_mut(a) {
        o.card = Arc::new(back);
        o.melded = vec![card_a.clone(), card_b];
        // Rule 110.5b: "it enters tapped".
        o.put_onto_battlefield_tapped = tapped;
    }
    let melded = zones::move_to_battlefield(s, a, controller, false);
    if melded.is_none() {
        // It couldn't enter: both cards stay in exile, as they were.
        if let Some(o) = s.object_mut(a) {
            o.card = card_a;
            o.melded.clear();
            o.put_onto_battlefield_tapped = false;
        }
        s.objects.insert(b, second);
        zones::push_to_zone_list(s, b, Zone::Exile, false);
    }
    melded
}

/// The combined back face showing the printing of the set its first card
/// is from, when the game's card table has the back face's printing in
/// that set (display only; `GameState::complete_card_table` gives it the
/// printing of its front faces' set).
fn with_printing_of(mut back: CardDefinition, front: &CardDefinition) -> CardDefinition {
    let same_set = match (&back.printing, &front.printing) {
        (Some(b), Some(f)) => b.set == f.set,
        _ => false,
    };
    if !same_set {
        back.printing = None;
    }
    back
}

/// Rules 713.5c / 202.3c: the mana value of the melded permanent `obj`,
/// the sum of its cards' front faces', while its copiable values are its
/// own combined back face (not while it's a copy of something else, or
/// face down); `None` for anything else.
pub(crate) fn melded_mana_value(obj: &GameObject) -> Option<u32> {
    (!obj.melded.is_empty()
        && obj.original_card.is_none()
        && obj.face_down_as.is_none()
        && obj.card.is_meld_back_face())
    .then(|| obj.melded.iter().map(|c| c.mana_value()).sum())
}

/// Rule 713.8c: `ids`, the objects an instruction moved or is about to move,
/// with the other card of each melded permanent among them (each melded
/// permanent became two cards, and the instruction finds both), right after
/// the first; each listed once. Two objects that were the same object before
/// they moved are the cards of one melded permanent, for as long as both
/// stay there (400.7: one that has moved on since was another object). Where
/// the one an instruction knows of has moved on, the others that are still
/// where they went are found (731.3c).
pub(crate) fn with_other_melded_cards(s: &GameState, ids: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut all: Vec<ObjectId> = Vec::with_capacity(ids.len());
    for id in ids {
        if all.contains(&id) {
            continue;
        }
        all.push(id);
        let Some(o) = s.object(id) else {
            all.extend(cards_left_of(s, id));
            continue;
        };
        let Some((was, zone)) = (!o.is_on_battlefield())
            .then(|| o.former_id())
            .flatten()
            .map(|was| (was, o.zone))
        else {
            continue;
        };
        for o in s.objects.values() {
            if o.came_from(was) && o.zone == zone && !all.contains(&o.id) {
                all.push(o.id);
            }
        }
    }
    all
}

/// Rule 731.3c: the other cards of the permanent that became `gone` (a card
/// that has moved on since), in the public zone they went to with it.
fn cards_left_of(s: &GameState, gone: ObjectId) -> impl Iterator<Item = ObjectId> {
    let was = s
        .last_known
        .get(&gone)
        .map(|o| o.id)
        .filter(|was| *was != gone);
    s.objects
        .values()
        .filter(move |o| {
            was.is_some_and(|was| o.came_from(was))
                && matches!(
                    o.zone,
                    crate::zone::Zone::Graveyard(_) | crate::zone::Zone::Exile
                )
        })
        .map(|o| o.id)
}

/// Rules 731.3c / 713.8c: whether `card` and `known` are two cards that one
/// melded or merged permanent became: what happened to the permanent
/// ("a creature that died this turn") happened to each.
pub(crate) fn cards_of_one_permanent(s: &GameState, card: ObjectId, known: ObjectId) -> bool {
    card != known
        && s.last_known.get(&known).is_some_and(|was| {
            was.id != known
                && s.object(card)
                    .is_some_and(|o| !o.is_on_battlefield() && o.came_from(was.id))
        })
}

/// Rule 713.1a: a melded permanent of the meld pair whose combined back
/// face is `back`: the back face and its two cards (from the registry), for
/// setting up a position; `None` if `back` isn't a combined back face or
/// the registry lacks one of its cards.
pub fn melded_permanent(back: &CardDefinition) -> Option<(CardDefinition, Vec<CardDefinition>)> {
    let Some(Meld::BackFace { fronts }) = back.meld.as_deref() else {
        return None;
    };
    let cards = fronts
        .iter()
        .map(registry::card)
        .collect::<Option<Vec<_>>>()?;
    Some((back.clone(), cards))
}
