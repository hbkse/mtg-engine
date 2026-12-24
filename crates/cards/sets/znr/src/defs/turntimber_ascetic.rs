use crate::ids::TURNTIMBER_ASCETIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Turntimber Ascetic: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURNTIMBER_ASCETIC,
        "Turntimber Ascetic",
        "{4}{G}",
        &["Giant", "Cleric"],
        5,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
