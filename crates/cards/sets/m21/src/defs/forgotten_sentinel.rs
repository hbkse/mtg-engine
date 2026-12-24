use crate::ids::FORGOTTEN_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Forgotten Sentinel: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGOTTEN_SENTINEL,
        "Forgotten Sentinel",
        "{4}",
        &["Golem"],
        4,
        3,
    )
    .also_type(Artifact)
    .with_ability(Ability::enters_tapped())
}
