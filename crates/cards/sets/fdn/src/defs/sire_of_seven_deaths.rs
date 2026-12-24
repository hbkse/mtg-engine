use crate::ids::SIRE_OF_SEVEN_DEATHS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Sire of Seven Deaths: Reach, first strike, vigilance, menace, trample, lifelink. Ward—Pay 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIRE_OF_SEVEN_DEATHS,
        "Sire of Seven Deaths",
        "{7}",
        &["Eldrazi"],
        7,
        7,
    )
    .with_keywords(&[Reach, FirstStrike, Vigilance, Menace, Trample, Lifelink])
    .with_ability(Ability::ward("", 7))
}
