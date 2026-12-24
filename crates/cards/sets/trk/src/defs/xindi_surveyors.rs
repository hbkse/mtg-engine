use crate::helpers::*;
use crate::ids::XINDI_SURVEYORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Xindi Surveyors: Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XINDI_SURVEYORS,
        "Xindi Surveyors",
        "{2}{G}",
        &["Xindi", "Scientist"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], plus_one_counter(Objects::This)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
