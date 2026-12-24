use crate::helpers::*;
use crate::ids::AKOUM_HELLHOUND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Akoum Hellhound: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_HELLHOUND,
        "Akoum Hellhound",
        "{R}",
        &["Elemental", "Dog"],
        0,
        1,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
