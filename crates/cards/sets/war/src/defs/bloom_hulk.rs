use crate::ids::BLOOM_HULK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloom Hulk: When this creature enters, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOM_HULK,
        "Bloom Hulk",
        "{3}{G}",
        &["Plant", "Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::Proliferate)
            .with_text("When this creature enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
