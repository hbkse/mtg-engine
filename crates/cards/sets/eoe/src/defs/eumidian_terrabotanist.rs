use crate::helpers::*;
use crate::ids::EUMIDIAN_TERRABOTANIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eumidian Terrabotanist: Landfall — Whenever a land you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EUMIDIAN_TERRABOTANIST,
        "Eumidian Terrabotanist",
        "{1}{G}",
        &["Insect", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::gain_life(1))
            .with_text("Landfall — Whenever a land you control enters, you gain 1 life."),
    )
}
