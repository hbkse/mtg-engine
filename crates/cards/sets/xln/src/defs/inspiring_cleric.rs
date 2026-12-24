use crate::ids::INSPIRING_CLERIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Inspiring Cleric: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_CLERIC,
        "Inspiring Cleric",
        "{2}{W}",
        &["Vampire", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
