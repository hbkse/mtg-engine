use crate::ids::TIRELESS_MISSIONARIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tireless Missionaries: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIRELESS_MISSIONARIES,
        "Tireless Missionaries",
        "{4}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
