use crate::helpers::*;
use crate::ids::RITUAL_OF_STEEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ritual of Steel: Enchant creature
// When this Aura enters, draw a card at the beginning of the next turn's upkeep.
// Enchanted creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RITUAL_OF_STEEL,
        "Ritual of Steel",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text(
            "When this Aura enters, draw a card at the beginning of the next turn's upkeep.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
}
