use crate::ids::STREAKING_OILGORGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Streaking Oilgorger: Flying, haste
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — This creature has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREAKING_OILGORGER,
        "Streaking Oilgorger",
        "{4}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_ability(Ability::Keyword(Keyword::Flying))
    .with_ability(Ability::Keyword(Keyword::Haste))
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Lifelink)))
}
