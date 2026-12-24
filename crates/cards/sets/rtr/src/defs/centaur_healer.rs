use crate::ids::CENTAUR_HEALER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Centaur Healer: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_HEALER,
        "Centaur Healer",
        "{1}{G}{W}",
        &["Centaur", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
