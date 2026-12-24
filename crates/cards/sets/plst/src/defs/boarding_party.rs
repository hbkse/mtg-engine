use crate::ids::BOARDING_PARTY;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;

// Boarding Party: Haste
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOARDING_PARTY,
        "Boarding Party",
        "{5}{R}",
        &["Human", "Pirate"],
        6,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::cascade())
}
