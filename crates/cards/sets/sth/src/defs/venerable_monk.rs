use crate::ids::VENERABLE_MONK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Venerable Monk: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERABLE_MONK,
        "Venerable Monk",
        "{2}{W}",
        &["Human", "Monk", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
