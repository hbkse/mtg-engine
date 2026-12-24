use crate::ids::KEMBAS_SKYGUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kemba's Skyguard: Flying
// When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEMBAS_SKYGUARD,
        "Kemba's Skyguard",
        "{1}{W}{W}",
        &["Cat", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
