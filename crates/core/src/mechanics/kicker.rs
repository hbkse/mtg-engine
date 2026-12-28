//! Kicker (rule 702.33): an optional additional cost (118.8). The costs
//! chosen in the payment are added through the extension point
//! `mechanics::optional_additional_costs`; which were paid rides on the
//! stack entry and the permanent (`kicked`, `kicked_with`, 702.33d-f) and
//! is read by `Condition::Kicked` / `KickedWith` and kicker-dependent
//! targets (`TargetSpec::if_kicked`, 702.33g). A kicker cost that isn't
//! only mana ("Kicker—Sacrifice an artifact or creature",
//! `Ability::KickerCost`) has its other parts paid with the spell's other
//! additional costs, the objects they need named in the payment as usual.

use crate::ability::{Ability, Cost};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::mana::ManaCost;

impl Ability {
    /// Kicker [cost] (rule 702.33a); several `kicker` abilities are the
    /// card's several kicker costs (702.33f).
    pub fn kicker(cost: &str) -> Ability {
        Ability::Kicker(ManaCost::parse(cost).expect("bad kicker cost"))
    }

    /// "Kicker—[costs]" (rule 702.33a: the kicker cost may be any cost,
    /// such as "Sacrifice an artifact or creature").
    pub fn kicker_with(costs: Vec<Cost>) -> Ability {
        Ability::KickerCost(costs)
    }

    /// Multikicker [cost] (rule 702.33c): a kicker cost that may be paid
    /// any number of times.
    pub fn multikicker(cost: &str) -> Ability {
        Ability::Multikicker(ManaCost::parse(cost).expect("bad multikicker cost"))
    }
}

/// Rules 702.33c-d: how many times the payment kicks the spell: each
/// kicker cost once, a multikicker cost as many times as it's paid.
pub(crate) fn times_kicked(payment: &Payment) -> u32 {
    payment
        .additional
        .iter()
        .map(|c| match c {
            AdditionalCost::Kicker { times } => *times,
            AdditionalCost::KickerAt(_) => 1,
            _ => 0,
        })
        .sum()
}

/// A kicker cost of the card: its mana, the rest, and whether it's a
/// multikicker cost (702.33c).
pub(crate) fn kicker_costs(def: &CardDefinition) -> Vec<(ManaCost, Vec<Cost>, bool)> {
    def.abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Kicker(cost) => Some((cost.clone(), vec![], false)),
            Ability::Multikicker(cost) => Some((cost.clone(), vec![], true)),
            Ability::KickerCost(costs) => {
                let mut mana = ManaCost::default();
                let mut rest = vec![];
                for c in costs {
                    match c {
                        Cost::Mana(m) => mana.symbols.extend(m.symbols.iter().cloned()),
                        other => rest.push(other.clone()),
                    }
                }
                Some((mana, rest, false))
            }
            _ => None,
        })
        .collect()
}

/// Rules 702.33a / 601.2f: adds the mana of the kicker costs the payment
/// chooses to `total`. Returns which were paid, bit `i` for the `i`-th
/// (702.33f), and their parts that aren't mana (paid with the spell's
/// other additional costs, 601.2h).
pub(crate) fn add_costs(
    def: &CardDefinition,
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<(u32, Vec<Cost>), InvalidAction> {
    let mut kicked: u32 = 0;
    let mut other = vec![];
    let kickers = kicker_costs(def);
    for extra in &payment.additional {
        let (index, times) = match extra {
            AdditionalCost::KickerAt(i) => (*i, 1),
            AdditionalCost::Kicker { times } => (0, *times),
            _ => continue,
        };
        let Some((mana, rest, multi)) = kickers.get(index) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-such-kicker",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        };
        // Rule 702.33c: only multikicker may be paid more than once
        // (and 702.33f: each of several kicker costs once).
        if (times != 1 && !*multi) || kicked & (1 << index) != 0 {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-kicker-once"),
            });
        }
        if times == 0 {
            continue;
        }
        for _ in 0..times {
            total.symbols.extend(mana.symbols.iter().cloned());
            other.extend(rest.iter().cloned());
        }
        kicked |= 1 << index;
    }
    Ok((kicked, other))
}
