use crate::helpers::*;
use crate::ids::ICECAVE_CRASHER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Icecave Crasher: Trample
// Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICECAVE_CRASHER,
        "Icecave Crasher",
        "{3}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 0)).with_text(
            "Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn.",
        ),
    )
}
