use crate::helpers::*;
use crate::ids::TERRITORIAL_BALOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Territorial Baloth: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_BALOTH,
        "Territorial Baloth",
        "{4}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
