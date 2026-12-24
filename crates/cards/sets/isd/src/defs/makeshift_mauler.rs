use crate::helpers::*;
use crate::ids::MAKESHIFT_MAULER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Makeshift Mauler: As an additional cost to cast this spell, exile a creature card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKESHIFT_MAULER,
        "Makeshift Mauler",
        "{3}{U}",
        &["Zombie", "Horror"],
        4,
        5,
    )
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
}
