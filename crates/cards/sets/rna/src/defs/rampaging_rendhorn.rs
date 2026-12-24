use crate::ids::RAMPAGING_RENDHORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rampaging Rendhorn: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_RENDHORN,
        "Rampaging Rendhorn",
        "{4}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(Ability::riot())
}
