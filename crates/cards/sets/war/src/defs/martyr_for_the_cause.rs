use crate::ids::MARTYR_FOR_THE_CAUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Martyr for the Cause: When this creature dies, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARTYR_FOR_THE_CAUSE,
        "Martyr for the Cause",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::Proliferate).with_text("When this creature dies, proliferate."),
    )
}
