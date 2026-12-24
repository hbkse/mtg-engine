//! Escalate (rule 702.120): a static ability of a modal spell: "Escalate
//! [cost]" means "For each mode you choose beyond the first as you cast
//! this spell, you pay an additional [cost]" (702.120a), paid like any
//! additional cost (601.2f-h).
//!
//! - The keyword is `Ability::Escalate`, the costs it lists ("{1}{W}",
//!   "Discard a card", "Tap an untapped creature you control"), on a "choose
//!   one or more" spell (700.2d: `modal_choose(n, ..).choosing_at_least(1)`).
//! - Casting it: `casting::total_cost` adds, for each mode chosen beyond the
//!   first, the mana to the total cost and the other costs to the costs paid
//!   with it ([`add_costs`]); they're additional costs, so they're paid
//!   whatever pays the mana cost (118.9), and don't change the mana value
//!   (202.3).

use crate::ability::{Ability, Cost};
use crate::card::CardDefinition;
use crate::mana::ManaCost;

impl CardDefinition {
    /// "Escalate [mana]" (rule 702.120a), after the spell's modes.
    pub fn escalate(self, cost: &str) -> CardDefinition {
        self.escalate_with(vec![Cost::Mana(
            ManaCost::parse(cost).expect("bad escalate cost"),
        )])
    }

    /// "Escalate—[costs]" (rule 702.120a): a cost that isn't only mana
    /// ("Escalate—Discard a card").
    pub fn escalate_with(self, costs: Vec<Cost>) -> CardDefinition {
        self.with_ability(Ability::Escalate(costs))
    }
}

/// The escalate costs among `abilities` (a spell's as it's cast).
pub fn escalate_costs(abilities: &[Ability]) -> Option<&[Cost]> {
    abilities.iter().find_map(|a| match a {
        Ability::Escalate(costs) => Some(costs.as_slice()),
        _ => None,
    })
}

/// Rules 702.120a / 601.2f: with `modes` modes chosen, the escalate cost
/// once for each mode beyond the first: its mana added to `total`, the rest
/// returned to be paid with the spell's other additional costs (601.2h). A
/// "tap N untapped [filter]" part is one cost tapping N for each extra mode
/// (the creatures are named together).
pub(crate) fn add_costs(abilities: &[Ability], modes: usize, total: &mut ManaCost) -> Vec<Cost> {
    let Some(costs) = escalate_costs(abilities) else {
        return vec![];
    };
    let extra = modes.saturating_sub(1);
    if extra == 0 {
        return vec![];
    }
    let mut out = vec![];
    for cost in costs {
        match cost {
            Cost::Mana(m) => {
                for _ in 0..extra {
                    total.symbols.extend(m.symbols.iter().cloned());
                }
            }
            Cost::TapMatching {
                filter,
                count,
                together,
            } => out.push(Cost::TapMatching {
                filter: filter.clone(),
                count: count * extra,
                together: together.clone(),
            }),
            other => out.extend(std::iter::repeat_n(other.clone(), extra)),
        }
    }
    out
}
