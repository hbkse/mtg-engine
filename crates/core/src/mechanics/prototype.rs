//! Prototype (rules 702.160, 719): a prototype card has a second set of
//! mana cost, power and toughness, which it may be cast with.
//!
//! Built like the cards with an inset spell (`mechanics::inset_spell`): the
//! alternative characteristics are kept on the card
//! (`CardDefinition::prototype`), and the object being cast prototyped has
//! the card's characteristics with them (`CardDefinition::prototyped`) as
//! its `card`, the card it really is kept in `original_card`. Unlike an
//! inset spell's, they last onto the battlefield.
//!
//! Rules implemented here:
//! - 702.160a / 719.1 / 719.2: prototype is a static ability with a second
//!   set of mana cost, power and toughness (`with_prototype`); 719.2a:
//!   it's part of the copiable values (the field stays on every copy).
//! - 719.3: as a player casts the card, they choose whether to cast it
//!   prototyped (`GameAction::CastSpell::prototyped`); 719.3a: from the
//!   proposal on, only the alternative values are evaluated to see if it
//!   can be cast (`begin_casting`, before anything is checked, as 601.3e
//!   does for an Adventure).
//! - 719.3b / 105.2 / 202.2: the spell and the permanent it becomes have
//!   only the alternative mana cost, power and toughness (so its mana value
//!   is the prototype cost's, 202.3), and the colors of that cost's colored
//!   symbols: it keeps them as it moves to the stack and from there to the
//!   battlefield (`keeps_characteristics`, called from
//!   `zones::move_object`).
//! - 719.3c-d: a copy of a prototyped spell or permanent copies those
//!   values (they are its `card`, its copiable values, 707.2), so the copy
//!   is prototyped too (`CardDefinition::is_prototyped`).
//! - 719.4: anywhere else (and a card cast normally) it has only its
//!   normal characteristics: leaving the stack or the battlefield, it's
//!   the card in `original_card` again.
//! - 719.5: everything else (types, abilities, name) stays the same.

use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Rules 719.1 / 719.2: the second set of mana cost, power and toughness
/// in a prototype card's inset frame ("Prototype {1}{W} — 2/2").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Prototype {
    pub mana_cost: ManaCost,
    pub power: i32,
    pub toughness: i32,
}

impl CardDefinition {
    /// Rules 702.160a / 719.2: "Prototype {cost} — P/T".
    pub fn with_prototype(mut self, cost: &str, power: i32, toughness: i32) -> Self {
        self.prototype = Some(Box::new(Prototype {
            mana_cost: Self::cost(cost),
            power,
            toughness,
        }));
        self
    }

    /// Rule 702.160a: the card has prototype (it may not be using it).
    pub fn has_prototype(&self) -> bool {
        self.prototype.is_some()
    }

    /// Rules 719.3b / 719.5 / 105.2: these characteristics as a prototyped
    /// spell or permanent has them: the alternative mana cost, power and
    /// toughness, the colors of that cost (besides any its normal mana cost
    /// doesn't give it, such as a color indicator's), everything else the
    /// same; marked prototyped (719.3c-d). `None` without prototype.
    pub fn prototyped(&self) -> Option<CardDefinition> {
        let p = self.prototype.as_deref()?;
        let mut card = self.clone();
        let from_cost = self
            .mana_cost
            .as_ref()
            .map(ManaCost::colors)
            .unwrap_or_default();
        let new_colors = p.mana_cost.colors();
        card.colors = crate::mana::Color::ALL
            .into_iter()
            .filter(|c| {
                new_colors.contains(c) || (self.colors.contains(c) && !from_cost.contains(c))
            })
            .collect();
        card.mana_cost = Some(p.mana_cost.clone());
        card.power = Some(p.power);
        card.toughness = Some(p.toughness);
        card.is_prototyped = true;
        Some(card)
    }
}

/// Rules 719.3 / 719.3a: `card` is being cast prototyped; from the proposal
/// on (601.2a) it has only the prototyped characteristics, so everything
/// that decides whether and how it can be cast sees them. Fails if it has
/// no prototype.
pub(crate) fn begin_casting(s: &mut GameState, card: ObjectId) -> Result<(), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    // A face-down spell (708.2) has no prototype.
    let Some(prototyped) = own.prototyped().filter(|_| obj.face_down_as.is_none()) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-prototype",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    };
    s.log(msg!(
        "log-cast-prototyped",
        card = Arg::name(own.name.clone())
    ));
    if let Some(o) = s.object_mut(card) {
        o.card = Arc::new(prototyped);
        o.original_card = Some(own);
    }
    Ok(())
}

/// Rules 719.3b / 719.4: an object with prototyped characteristics keeps
/// them moving from `from` to `to` only as it's cast (to the stack) and as
/// the spell becomes a permanent (stack to battlefield).
pub(crate) fn keeps_characteristics(card: &CardDefinition, from: Zone, to: Zone) -> bool {
    card.is_prototyped && (to == Zone::Stack || (from == Zone::Stack && to == Zone::Battlefield))
}

/// Rules 707.9b / 719.3b: the object's own copiable values before any copy
/// effect, which a copy exception about "this [object]'s" values reads:
/// the card it is, prototyped if it was cast prototyped (or is a copy of a
/// prototyped spell, 719.3c-d).
pub(crate) fn own_values(obj: &GameObject) -> Arc<CardDefinition> {
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    if obj.card.is_prototyped && obj.card.oracle_id == own.oracle_id {
        obj.card.clone()
    } else {
        own
    }
}
