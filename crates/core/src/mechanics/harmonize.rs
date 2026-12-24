//! Harmonize (rule 702.180): "Harmonize [cost]" means "You may cast this
//! card from your graveyard by paying [cost] and tapping up to one untapped
//! creature you control rather than paying this spell's mana cost," "If you
//! cast this spell using its harmonize ability, its total cost is reduced
//! by an amount of generic mana equal to the tapped creature's power," and
//! "If the harmonize cost was paid, exile this card instead of putting it
//! anywhere else any time it would leave the stack" (702.180a).
//!
//! - The keyword is `Ability::Harmonize`; an effect may grant it ("gains
//!   harmonize until end of turn. Its harmonize cost is equal to its mana
//!   cost", `KeywordCost::ItsManaCost`), so the card's current abilities
//!   count.
//! - Casting it: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]) with `AlternativeCost::Harmonize`, whose cost
//!   replaces the mana cost (118.9a, extension point
//!   `mechanics::alternative_cost`, [`cost`]).
//! - The creature: named in the payment (`AdditionalCost::Harmonize`) as the
//!   harmonize cost is chosen (702.180b / 601.2b), checked with the other
//!   declared costs (`mechanics::declared_costs`, [`declared`]); its power
//!   reduces the total cost once that is determined (601.2f / 118.7a:
//!   generic mana only, an X counting as generic once its value is chosen,
//!   107.3; extension point `mechanics::declared_cost_reductions`,
//!   [`reduce`]); it's tapped as the total cost is paid (702.180b / 601.2h,
//!   [`pay`]). With no {T} symbol involved, summoning sickness doesn't
//!   matter (302.6).
//! - Exiled as it leaves the stack: the stack entry's exile flag, as for
//!   flashback (`resolve::leave_stack`).

use crate::ability::{Ability, Cost, KeywordCost};
use crate::action::{AdditionalCost, AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;

impl Ability {
    /// Harmonize [cost] (rule 702.180a).
    pub fn harmonize(cost: &str) -> Ability {
        Ability::Harmonize(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad harmonize cost"),
        ))
    }

    /// "[It] gains harmonize. Its harmonize cost is equal to its mana cost"
    /// (rule 702.180a, as a granted ability).
    pub fn harmonize_equal_to_mana_cost() -> Ability {
        Ability::Harmonize(KeywordCost::ItsManaCost)
    }
}

/// Rule 702.180a: harmonize lets the card be cast from its owner's
/// graveyard, and only from there, for its harmonize cost.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Harmonize) {
        return Ok(None);
    }
    if !s.in_graveyard_to_play_from(player, card.zone) {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    if !s
        .ability_list(card.id)
        .iter()
        .any(|a| matches!(a, Ability::Harmonize(_)))
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-harmonize",
                card = crate::i18n::Arg::name(&card.card.name)
            ),
        });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rule 702.180a: the harmonize cost replaces the mana cost (118.9a).
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let cost = abilities
        .iter()
        .find_map(|a| match a {
            Ability::Harmonize(cost) => Some(cost),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-harmonize",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    let mana = cost
        .for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    Ok((mana, vec![]))
}

/// Rule 702.180a: whether `player` may tap `id` for a harmonize cost: an
/// untapped creature they control.
pub fn can_tap_for_harmonize(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player && !o.tapped)
        && s.is_creature(id)
}

/// Rules 702.180a-b / 601.2b: the creature the payment names to tap for
/// the harmonize cost, checked: at most one, an untapped creature `player`
/// controls, paying for nothing else, and only with the harmonize cost.
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<Option<ObjectId>, InvalidAction> {
    let named: Vec<ObjectId> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Harmonize(id) => Some(*id),
            _ => None,
        })
        .collect();
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    match named.as_slice() {
        [] => Ok(None),
        _ if payment.alternative != Some(AlternativeCost::Harmonize) => {
            bad(crate::i18n::msg!("errors-harmonize-not-paid"))
        }
        [id] if can_tap_for_harmonize(s, player, *id) => {
            // A creature tapped for harmonize pays for nothing else: not
            // convoke and the like, and not a {T} mana ability activated
            // while paying (601.2g comes before 601.2h).
            crate::engine::tap_to_pay::check_distinct(payment)?;
            let tapped_for_mana = payment.mana_sources.iter().any(|m| {
                m.source == *id
                    && matches!(s.ability_list(*id).get(m.ability),
                        Some(Ability::Activated(a)) if a.costs.contains(&Cost::Tap))
            });
            if tapped_for_mana {
                return bad(crate::i18n::msg!("errors-harmonize-mana"));
            }
            Ok(Some(*id))
        }
        [_] => bad(crate::i18n::msg!("errors-harmonize-creature")),
        _ => bad(crate::i18n::msg!("errors-harmonize-one")),
    }
}

/// Rules 702.180a / 601.2f / 118.7a: the total cost reduced by generic
/// mana equal to the tapped creature's power, judged as the total cost is
/// determined (before anything is paid); an X in it counts as the generic
/// mana it was chosen to be (107.3).
pub(crate) fn reduce(s: &GameState, tapped: Option<ObjectId>, cost: ManaCost, x: u32) -> ManaCost {
    let power = tapped.and_then(|id| s.power(id)).unwrap_or(0);
    if power <= 0 {
        return cost;
    }
    let mut cost = cost;
    crate::engine::casting::reduce_generic_with_x(&mut cost, power as u32, x);
    cost
}

/// Rules 702.180b / 601.2h: taps the creature as the total cost is paid.
pub(crate) fn pay(s: &mut GameState, tapped: Option<ObjectId>) {
    if let Some(id) = tapped {
        crate::engine::status::tap(s, id);
    }
}
