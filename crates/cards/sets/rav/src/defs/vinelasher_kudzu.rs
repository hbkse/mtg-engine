use crate::helpers::*;
use crate::ids::VINELASHER_KUDZU;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vinelasher Kudzu: Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINELASHER_KUDZU,
        "Vinelasher Kudzu",
        "{1}{G}",
        &["Plant"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::plus_one_counters_on_self(1)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
