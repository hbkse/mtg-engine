use crate::ids::HUATLIS_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Huatli's Raptor: Vigilance
// When this creature enters, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUATLIS_RAPTOR,
        "Huatli's Raptor",
        "{G}{W}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::Proliferate)
            .with_text("When this creature enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
