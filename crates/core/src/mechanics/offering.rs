//! Offering (rule 702.48): "[Quality] offering" means "As an additional
//! cost to cast this spell, you may sacrifice a [quality] permanent. If you
//! chose to pay the additional cost, this spell's total cost is reduced by
//! the sacrificed permanent's mana cost, and you may cast this spell any
//! time you could cast an instant" (702.48a).
//!
//! - The keyword is `Ability::Offering`. The permanent is named in the
//!   payment (`AdditionalCost::Offering`, 702.48b / 601.2b), checked with
//!   the other declared costs ([`declared`]) and sacrificed as the total
//!   cost is paid ([`pay`], 601.2h).
//! - Naming one lets the spell be cast as though it had flash
//!   ([`gives_flash`], asked by `casting::check_may_begin_casting`).
//! - The total cost is reduced by its mana cost, colored and colorless
//!   symbols included, any excess reducing generic mana (702.48c, 118.7;
//!   [`reduce`]). It's an additional cost, so it applies to an alternative
//!   cost too (118.9d).

use crate::ability::Ability;
use crate::action::{AdditionalCost, Payment};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// "[Quality] offering" (rule 702.48a): `quality` is what's sacrificed
    /// ("Goblin offering": `ObjectFilter::permanent().subtype("Goblin")`).
    pub fn offering(quality: ObjectFilter) -> Ability {
        Ability::Offering(quality)
    }
}

fn has_offering(abilities: &[Ability]) -> bool {
    abilities.iter().any(|a| matches!(a, Ability::Offering(_)))
}

fn named(payment: &Payment) -> Vec<ObjectId> {
    payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Offering(id) => Some(*id),
            _ => None,
        })
        .collect()
}

/// For clients: the permanents `player` could sacrifice for the offering of
/// a spell with these abilities (rules 702.48a, 101.2).
pub fn sacrifice_candidates(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            !s.cant_be_sacrificed(*id)
                && abilities.iter().any(|a| {
                    matches!(a, Ability::Offering(quality)
                        if crate::engine::targets::object_matches(s, quality, *id, Asker::new(player, None)))
                })
        })
        .collect()
}

/// Rules 702.48a / 601.3c: whether the payment sacrifices a permanent for
/// the spell's offering, so it may be cast any time an instant could be
/// (`declared` checks the permanent).
pub(crate) fn gives_flash(abilities: &[Ability], payment: &Payment) -> bool {
    has_offering(abilities) && !named(payment).is_empty()
}

/// Rules 702.48a-b / 601.2b: the permanent the payment names to sacrifice
/// for offering, checked.
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Option<ObjectId>, InvalidAction> {
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    let id = match named(payment).as_slice() {
        [] => return Ok(None),
        [id] => *id,
        _ => return bad(msg!("errors-offering-one")),
    };
    // Rule 601.2h: one sacrifice pays one cost.
    let pays_another = payment.additional.iter().any(|c| {
        matches!(c, AdditionalCost::Sacrifice(o)
            | AdditionalCost::Casualty(o)
            | AdditionalCost::Emerge(o)
            | AdditionalCost::Return(o) if *o == id)
    });
    if pays_another || !sacrifice_candidates(s, player, abilities).contains(&id) {
        return bad(msg!("errors-offering-sacrifice"));
    }
    Ok(Some(id))
}

/// Rules 702.48a / 702.48c / 601.2f: the total cost reduced by the
/// sacrificed permanent's mana cost; one without a mana cost reduces
/// nothing. `x` is the value chosen for an X in the total cost.
pub(crate) fn reduce(
    s: &GameState,
    sacrificed: Option<ObjectId>,
    cost: ManaCost,
    x: u32,
) -> ManaCost {
    let Some(reduction) = sacrificed
        .and_then(|id| s.characteristics(id))
        .and_then(|c| c.mana_cost.clone())
    else {
        return cost;
    };
    // Rules 107.3 / 601.2f: the X chosen is generic mana by now.
    let mut cost = if cost.x_count() > 0 {
        crate::engine::tap_to_pay::with_x(&cost, x)
    } else {
        cost
    };
    crate::engine::casting::reduce_by_mana(&mut cost, &reduction, 1);
    cost
}

/// Rules 702.48b / 601.2h: sacrifices the permanent as the total cost is
/// paid.
pub(crate) fn pay(s: &mut GameState, sacrificed: Option<ObjectId>) -> Option<ObjectId> {
    crate::engine::zones::sacrifice_paying(s, sacrificed?, None)
}
