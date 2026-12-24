use crate::ids::RUSTED_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Rusted Sentinel: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSTED_SENTINEL, "Rusted Sentinel", "{4}", &["Golem"], 3, 4)
        .also_type(Artifact)
        .with_ability(Ability::enters_tapped())
}
