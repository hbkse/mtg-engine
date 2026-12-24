use crate::helpers::*;
use crate::ids::PROWLING_FELIDAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prowling Felidar: Vigilance
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_FELIDAR,
        "Prowling Felidar",
        "{3}{W}",
        &["Cat", "Beast"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::plus_one_counters_on_self(1)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
