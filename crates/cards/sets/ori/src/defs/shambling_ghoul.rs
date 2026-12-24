use crate::ids::SHAMBLING_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Shambling Ghoul: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_GHOUL,
        "Shambling Ghoul",
        "{1}{B}",
        &["Zombie"],
        2,
        3,
    )
    .with_ability(Ability::enters_tapped())
}
