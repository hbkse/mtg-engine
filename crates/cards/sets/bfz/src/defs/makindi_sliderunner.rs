use crate::helpers::*;
use crate::ids::MAKINDI_SLIDERUNNER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Makindi Sliderunner: Trample
// Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKINDI_SLIDERUNNER,
        "Makindi Sliderunner",
        "{1}{R}",
        &["Beast"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 1))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn."),
    )
}
