use crate::ids::DIREGRAF_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Diregraf Ghoul: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIREGRAF_GHOUL, "Diregraf Ghoul", "{B}", &["Zombie"], 2, 2)
        .with_ability(Ability::enters_tapped())
}
