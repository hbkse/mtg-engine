//! Forage (rule 701.61; 701.61a): "To forage means 'Exile three cards from your
//! graveyard or sacrifice a Food.'" The player who forages chooses which.
//!
//! - As a cost of an activated ability or an additional cost of a spell
//!   (`Cost::Forage`, `Cost::ForageOrPay` for "forage or pay [mana]",
//!   118.8): the payment names the three cards (`AdditionalCost::Exile`)
//!   or the Food (`AdditionalCost::Sacrifice`); `engine::costs` calls
//!   [`check`] and [`pay`]. A cast permission's
//!   costs ("by foraging in addition to paying their other costs",
//!   `StaticAbility::MayPlay::additional_costs`) are paid the same way.
//! - As something resolves ("you may forage. If you do / When you do",
//!   `ResolutionCost::Forage`, 118.12a): the payer chooses among the ways
//!   they can pay it (`EffectChoice::ChooseCost`).
//! - Every way of foraging is recorded as `GameEvent::Foraged` ("whenever
//!   you forage", [`Trigger::forages`]); sacrificing a Food to forage is
//!   also a sacrifice ("whenever you sacrifice a Food").

use crate::ability::{Trigger, Who};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;
use crate::zone::Zone;

/// Rule 701.61a: the number of cards foraging exiles from a graveyard.
pub(crate) const CARDS: usize = 3;

/// A Food (rule 701.61a: "sacrifice a Food"), of the player who forages.
pub(crate) fn food() -> ObjectFilter {
    ObjectFilter::permanent().subtype("Food")
}

impl Trigger {
    /// "Whenever [who] forage(s)" (rule 701.61a).
    pub fn forages(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Foraged).by(who))
    }
}

/// Rule 701.61a: checks that the payment forages: three different cards
/// in `player`'s graveyard (`exiled`) or a Food they control (`food`).
/// With nothing named, `or_pay` ("forage or pay [mana]") pays the mana
/// instead (added to the total cost).
pub(crate) fn check(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    exiled: &[ObjectId],
    food_named: Option<ObjectId>,
    or_pay: bool,
) -> Result<(), InvalidAction> {
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    match (exiled, food_named) {
        ([], None) if or_pay => Ok(()),
        ([], None) => bad(crate::i18n::msg!("errors-forage-name")),
        ([], Some(id)) => {
            let ok = s
                .object(id)
                .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
                && crate::engine::targets::object_matches(
                    s,
                    &food(),
                    id,
                    Asker::new(player, Some(source)),
                );
            if ok {
                Ok(())
            } else {
                bad(crate::i18n::msg!("errors-forage-food"))
            }
        }
        (cards, _) => {
            let ok = cards.len() == CARDS
                && cards
                    .iter()
                    .all(|id| s.player(player).graveyard.contains(id));
            if ok {
                Ok(())
            } else {
                bad(crate::i18n::msg!("errors-forage-exile"))
            }
        }
    }
}

/// Rule 701.61a: forages with what [`check`] accepted (nothing when the
/// mana was paid instead); returns the objects that paid the cost (the
/// cards in exile, the sacrificed Food) and records the forage.
pub(crate) fn pay(
    s: &mut GameState,
    player: PlayerId,
    exiled: &[ObjectId],
    food_named: Option<ObjectId>,
) -> Vec<ObjectId> {
    let mut paid = vec![];
    if !exiled.is_empty() {
        for id in exiled {
            s.log(msg!("log-exiled-to-forage", card = s.name_arg(*id)));
            paid.extend(crate::engine::zones::move_object(s, *id, Zone::Exile));
        }
    } else if let Some(id) = food_named {
        paid.extend(crate::engine::zones::sacrifice(s, id));
    } else {
        return paid;
    }
    foraged(s, player);
    paid
}

/// Rule 701.61a: `player` foraged ("whenever you forage").
pub(crate) fn foraged(s: &mut GameState, player: PlayerId) {
    s.log(msg!("log-forages", player = s.player_arg(player)));
    crate::engine::triggers::fire(s, GameEvent::Foraged { player });
}
