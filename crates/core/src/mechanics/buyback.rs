//! Buyback (rule 702.27): "Buyback [cost]" means "You may pay an
//! additional [cost] as you cast this spell" and "If the buyback cost was
//! paid, put this spell into its owner's hand instead of into that
//! player's graveyard as it resolves" (702.27a).
//!
//! How it's built: the keyword is `Ability::Buyback` with its costs (mana,
//! "Sacrifice three Islands", "Discard two cards"); the payment declares it
//! with `AdditionalCost::Buyback`, its mana added to the total cost and its
//! other parts paid with the spell's other additional costs through the
//! extension point `mechanics::optional_additional_costs` ([`add_costs`],
//! 601.2f-h). Paid, it's recorded on the spell (`CostsPaid::buyback`), and
//! as the spell finishes resolving the extension point
//! `mechanics::resolved_spell_destination` puts it into its owner's hand
//! ([`to_hand_on_resolution`], 608.2n). A spell countered or otherwise
//! leaving the stack goes where it would; a copy has no card to return
//! (707.10).

use crate::ability::{Ability, Cost, StaticAbility};
use crate::action::{AdditionalCost, Payment};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::zone::Zone;

impl Ability {
    /// "Buyback [mana cost]" (rule 702.27a).
    pub fn buyback(cost: &str) -> Ability {
        Ability::Buyback(vec![Cost::Mana(
            ManaCost::parse(cost).expect("bad buyback cost"),
        )])
    }

    /// "Buyback—[costs]" (rule 702.27a: "Buyback—Sacrifice three
    /// Islands").
    pub fn buyback_with(costs: Vec<Cost>) -> Ability {
        Ability::Buyback(costs)
    }
}

/// The spell's buyback costs, if it has buyback.
pub fn buyback_costs(abilities: &[Ability]) -> Option<&Vec<Cost>> {
    abilities.iter().find_map(|a| match a {
        Ability::Buyback(costs) => Some(costs),
        _ => None,
    })
}

/// Whether the payment pays the buyback cost.
pub(crate) fn declared(payment: &Payment) -> bool {
    payment.additional.contains(&AdditionalCost::Buyback)
}

/// `costs` as they are now: "buyback costs cost {2} less"
/// (`StaticAbility::BuybackCostReduction`) takes generic mana off their mana
/// (rule 118.7a), and nothing off anything else.
pub(crate) fn reduced(s: &GameState, costs: &[Cost]) -> Vec<Cost> {
    let _layers = s.layer_session();
    let less: u32 = s
        .static_sources()
        .flat_map(|src| s.active_statics(src))
        .map(|st| match st {
            StaticAbility::BuybackCostReduction { amount } => amount,
            _ => 0,
        })
        .sum();
    costs
        .iter()
        .map(|c| match c {
            Cost::Mana(m) => {
                let mut m = m.clone();
                crate::engine::casting::reduce_generic(&mut m, less);
                Cost::Mana(m)
            }
            other => other.clone(),
        })
        .collect()
}

/// Rules 702.27a / 601.2f: with the buyback cost paid, adds its mana to
/// `total` and returns its other parts (paid with the spell's other
/// additional costs, 601.2h).
pub(crate) fn add_costs(
    s: &GameState,
    abilities: &[Ability],
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<Vec<Cost>, InvalidAction> {
    if !declared(payment) {
        return Ok(vec![]);
    }
    let Some(costs) = buyback_costs(abilities) else {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-buyback"),
        });
    };
    let mut rest = vec![];
    for c in reduced(s, costs) {
        match c {
            Cost::Mana(m) => total.symbols.extend(m.symbols),
            other => rest.push(other),
        }
    }
    Ok(rest)
}

/// Rules 702.27a / 608.2n: a spell whose buyback cost was paid goes to its
/// owner's hand as it finishes resolving. Returns whether it moved it.
pub(crate) fn to_hand_on_resolution(s: &mut GameState, spell: ObjectId) -> bool {
    let Some(obj) = s.object(spell) else {
        return false;
    };
    if obj.zone != Zone::Stack || obj.is_copy || !obj.costs_paid.buyback {
        return false;
    }
    let owner = obj.owner;
    s.log(msg!("log-to-hand-instead", card = s.name_arg(spell)));
    crate::engine::zones::move_object(s, spell, Zone::Hand(owner));
    true
}
