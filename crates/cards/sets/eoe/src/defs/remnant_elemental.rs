use crate::helpers::*;
use crate::ids::REMNANT_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Remnant Elemental: Reach
// Landfall — Whenever a land you control enters, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REMNANT_ELEMENTAL,
        "Remnant Elemental",
        "{1}{R}",
        &["Elemental"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 0))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+0 until end of turn."),
    )
}
