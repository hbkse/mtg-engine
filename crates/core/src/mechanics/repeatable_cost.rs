//! "As an additional cost to cast this spell, you may pay [cost] any number
//! of times" (rules 118.8, 601.2b): an optional additional cost that isn't
//! kicker (paying it doesn't kick the spell, 702.33d) nor replicate. Squad
//! (702.157a, `mechanics::squad`) is one with a triggered ability.
//!
//! - the cost is `Ability::RepeatableAdditionalCost`, one for each cost of
//!   "you may pay [A] and/or [B] any number of times", or `Ability::Squad`;
//! - the payment chooses it with `AdditionalCost::Repeatable { instance,
//!   times }`; its mana is added to the total cost `times` times through
//!   `mechanics::optional_additional_costs` ([`add_costs`], 601.2f), and its
//!   other parts paid `times` times with the spell's other additional costs;
//! - how many times each was paid rides on the spell
//!   (`CostsPaid::repeatable`), read as `Quantity::TimesPaid(instance)` ("for
//!   each additional {1}{R} you paid"), by its number of targets too
//!   (601.2c); a copy of the spell has the same (707.10).

use crate::ability::{Ability, Cost};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::mana::ManaCost;

impl Ability {
    /// "As an additional cost to cast this spell, you may pay [cost] any
    /// number of times" (rule 118.8).
    pub fn repeatable_additional_cost(cost: &str) -> Ability {
        Ability::RepeatableAdditionalCost(
            ManaCost::parse(cost).expect("bad repeatable additional cost"),
        )
    }
}

/// The card's repeatable additional costs, in order: each one's mana and its
/// other parts.
pub(crate) fn instances(def: &CardDefinition) -> Vec<(ManaCost, Vec<Cost>)> {
    def.abilities
        .iter()
        .filter_map(|a| match a {
            Ability::RepeatableAdditionalCost(c) => Some((c.clone(), vec![])),
            Ability::Squad(costs) => {
                let mut mana = ManaCost::default();
                let mut rest = vec![];
                for c in costs {
                    match c {
                        Cost::Mana(m) => mana.symbols.extend(m.symbols.iter().cloned()),
                        other => rest.push(other.clone()),
                    }
                }
                Some((mana, rest))
            }
            _ => None,
        })
        .collect()
}

/// How many times the payment pays each repeatable additional cost, by its
/// position (none when it pays none).
pub(crate) fn declared(payment: &Payment) -> Vec<u32> {
    let mut paid = vec![];
    for c in &payment.additional {
        if let AdditionalCost::Repeatable { instance, times } = c
            && *times > 0
        {
            if paid.len() <= *instance {
                paid.resize(*instance + 1, 0);
            }
            paid[*instance] = *times;
        }
    }
    paid
}

/// Rules 118.8 / 601.2f: adds the mana of the repeatable additional costs
/// the payment pays to `total`, each `times` times; each is named at most
/// once. Returns their parts that aren't mana.
pub(crate) fn add_costs(
    def: &CardDefinition,
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<Vec<Cost>, InvalidAction> {
    let costs = instances(def);
    let mut other = vec![];
    let mut named = vec![];
    for extra in &payment.additional {
        let AdditionalCost::Repeatable { instance, times } = extra else {
            continue;
        };
        let Some((mana, rest)) = costs.get(*instance) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-such-repeatable-cost",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        };
        if named.contains(instance) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-repeatable-cost-once"),
            });
        }
        named.push(*instance);
        for _ in 0..*times {
            total.symbols.extend(mana.symbols.iter().cloned());
            other.extend(rest.iter().cloned());
        }
    }
    Ok(other)
}
