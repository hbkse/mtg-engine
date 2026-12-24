use crate::ids::SCARWOOD_TREEFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Scarwood Treefolk: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARWOOD_TREEFOLK,
        "Scarwood Treefolk",
        "{3}{G}",
        &["Treefolk"],
        3,
        5,
    )
    .with_ability(Ability::enters_tapped())
}
