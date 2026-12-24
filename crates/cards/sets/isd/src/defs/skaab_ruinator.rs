use crate::helpers::*;
use crate::ids::SKAAB_RUINATOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::FilterZone;

// Skaab Ruinator: As an additional cost to cast this spell, exile three creature cards from your graveyard.
// Flying
// You may cast this card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKAAB_RUINATOR,
        "Skaab Ruinator",
        "{1}{U}{U}",
        &["Zombie", "Horror"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
}
