use crate::helpers::*;
use crate::ids::HEADLESS_SKAAB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Headless Skaab: As an additional cost to cast this spell, exile a creature card from your graveyard.
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADLESS_SKAAB,
        "Headless Skaab",
        "{2}{U}",
        &["Zombie", "Warrior"],
        3,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(Ability::enters_tapped())
}
