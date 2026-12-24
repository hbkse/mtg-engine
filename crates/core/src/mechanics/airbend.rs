//! Airbend (keyword action 701.65): "airbend [objects]" exiles those
//! permanents and/or spells; for each card exiled this way, for as long as
//! it remains exiled, its owner may cast it by paying {2} rather than
//! paying its mana cost (701.65a).
//!
//! - The action is `Effect::Airbend` ([`airbend`]): a spell leaves the
//!   stack with its stack entry; a token or a copy of a spell exiled this
//!   way isn't a card (it ceases to exist, 704.5d / 707.10a), so only cards
//!   are marked (`GameObject::airbent`, a new object elsewhere, 400.7).
//! - Casting it: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]) with `AlternativeCost::Airbend`, whose cost is
//!   {2} (118.9a, extension point `mechanics::alternative_cost`, [`cost`]).
//! - Rule 701.65b: "whenever you airbend" triggers once when a player
//!   exiles one or more objects as a result of an instruction to airbend
//!   (`GameEvent::Bent` with `Bending::Air`).

use crate::ability::Cost;
use crate::action::{AlternativeCost, Payment};
use crate::effect::{Effect, Objects};
use crate::engine::{triggers, zones};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

impl Effect {
    /// "Airbend [objects]" (rule 701.65a).
    pub fn airbend(what: Objects) -> Effect {
        Effect::Airbend(what)
    }
}

/// Rule 701.65a: `player` airbends `objects` (permanents and/or spells):
/// each is exiled, and each card exiled this way may be cast by its owner
/// for {2} while it remains exiled. Rule 701.65b: if anything was exiled,
/// `player` airbent. Returns the exiled cards.
pub(crate) fn airbend(
    s: &mut GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Vec<ObjectId> {
    let mut exiled = vec![];
    let mut any = false;
    for id in objects {
        let Some(zone) = s.object(id).map(|o| o.zone) else {
            continue;
        };
        if !matches!(zone, Zone::Battlefield | Zone::Stack) {
            continue;
        }
        // A spell leaves the stack, its stack entry with it.
        s.take_spell_entry(id);
        s.log(msg!("log-airbent", card = s.name_arg(id)));
        any = true;
        if let Some(new) = zones::move_object(s, id, Zone::Exile)
            && let Some(o) = s.object_mut(new)
            && o.zone == Zone::Exile
        {
            if !o.card.is_token {
                o.airbent = true;
            }
            exiled.push(new);
        }
    }
    if any {
        triggers::fire(
            s,
            GameEvent::Bent {
                player,
                bending: crate::event::Bending::Air,
            },
        );
    }
    exiled
}

/// Rule 701.65a: the owner of an airbent card in exile may cast it by
/// paying {2} rather than its mana cost.
pub(crate) fn cast_permission(
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Airbend) {
        return Ok(None);
    }
    if card.zone != Zone::Exile || !card.airbent || card.owner != player {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rule 701.65a: {2} rather than its mana cost.
pub(crate) fn cost() -> (ManaCost, Vec<Cost>) {
    (ManaCost::parse("{2}").expect("valid cost"), vec![])
}
