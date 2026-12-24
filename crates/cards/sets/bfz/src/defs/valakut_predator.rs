use crate::helpers::*;
use crate::ids::VALAKUT_PREDATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Valakut Predator: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALAKUT_PREDATOR,
        "Valakut Predator",
        "{2}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
