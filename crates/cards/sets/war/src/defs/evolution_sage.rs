use crate::helpers::*;
use crate::ids::EVOLUTION_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Evolution Sage: Landfall — Whenever a land you control enters, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVOLUTION_SAGE,
        "Evolution Sage",
        "{2}{G}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::Proliferate)
            .with_text("Landfall — Whenever a land you control enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
