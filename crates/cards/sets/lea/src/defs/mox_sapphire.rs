use crate::ids::MOX_SAPPHIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Blue;

// Mox Sapphire: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_SAPPHIRE, "Mox Sapphire", "{0}")
        .with_ability(Ability::tap_for_mana(Blue))
}
