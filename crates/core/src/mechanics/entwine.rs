//! Entwine (rule 702.42): a static ability of a modal spell: "Entwine
//! [cost]" means "You may choose all modes of this spell instead of just
//! the number specified. If you do, you pay an additional [cost]"
//! (702.42a).
//!
//! - The keyword is `Ability::Entwine`, on a modal spell
//!   (`modal(..)` / `modal_choose(..)`).
//! - Choosing every mode (`CastSpell::modes`, in the order written, 702.42b)
//!   is what entwines the spell, so the payment declares nothing:
//!   `CardDefinition::cast_target_specs_for_modes` allows it ([`entwined`])
//!   and `casting::total_cost` adds the cost ([`add_costs`]), paid like any
//!   additional cost (601.2f-h).

use crate::ability::{Ability, Cost};
use crate::card::CardDefinition;
use crate::mana::ManaCost;

impl Ability {
    /// "Entwine [mana cost]" (rule 702.42a).
    pub fn entwine(cost: &str) -> Ability {
        Ability::Entwine(vec![Cost::Mana(
            ManaCost::parse(cost).expect("bad entwine cost"),
        )])
    }

    /// "Entwine—[costs]" (rule 702.42a: "Entwine—Sacrifice two lands").
    pub fn entwine_with(costs: Vec<Cost>) -> Ability {
        Ability::Entwine(costs)
    }
}

/// The spell's entwine cost, if it has entwine.
pub fn entwine_costs(abilities: &[Ability]) -> Option<&[Cost]> {
    abilities.iter().find_map(|a| match a {
        Ability::Entwine(costs) => Some(costs.as_slice()),
        _ => None,
    })
}

/// Rule 702.42a: whether choosing `modes` entwines the spell: all of its
/// modes, each once, when the number it specifies is fewer.
pub(crate) fn entwined(card: &CardDefinition, modes: &[usize]) -> bool {
    entwine_costs(&card.abilities).is_some()
        && card.spell_ability().is_some_and(|spell| {
            spell.modes.len() > spell.choose.max(1) as usize
                && modes.iter().copied().eq(0..spell.modes.len())
        })
}

/// Rules 702.42a / 601.2f: when the modes chosen entwine the spell, the
/// entwine cost: its mana added to `total`, the rest returned to be paid
/// with the spell's other additional costs (601.2h).
pub(crate) fn add_costs(card: &CardDefinition, modes: &[usize], total: &mut ManaCost) -> Vec<Cost> {
    let mut rest = vec![];
    if !entwined(card, modes) {
        return rest;
    }
    for cost in entwine_costs(&card.abilities).unwrap_or_default() {
        match cost {
            Cost::Mana(m) => total.symbols.extend(m.symbols.iter().cloned()),
            other => rest.push(other.clone()),
        }
    }
    rest
}
