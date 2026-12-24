use crate::ids::ARASHIN_CLERIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arashin Cleric: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARASHIN_CLERIC,
        "Arashin Cleric",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
