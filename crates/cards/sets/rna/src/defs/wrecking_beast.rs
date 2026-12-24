use crate::ids::WRECKING_BEAST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Wrecking Beast: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRECKING_BEAST,
        "Wrecking Beast",
        "{5}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(Ability::riot())
    .with_keywords(&[Keyword::Trample])
}
