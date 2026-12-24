use crate::ids::MARDU_OUTRIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Mardu Outrider: As an additional cost to cast this spell, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_OUTRIDER,
        "Mardu Outrider",
        "{1}{B}{B}",
        &["Orc", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
}
