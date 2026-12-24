use crate::ids::ARBORBACK_STOMPER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arborback Stomper: Trample
// When this creature enters, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBORBACK_STOMPER,
        "Arborback Stomper",
        "{3}{G}{G}",
        &["Beast"],
        5,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(5))
            .with_text("When this creature enters, you gain 5 life."),
    )
}
