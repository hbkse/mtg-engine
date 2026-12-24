use crate::helpers::*;
use crate::ids::STITCHED_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Stitched Drake: As an additional cost to cast this spell, exile a creature card from your graveyard.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHED_DRAKE,
        "Stitched Drake",
        "{1}{U}{U}",
        &["Zombie", "Drake"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
}
