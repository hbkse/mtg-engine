use crate::helpers::*;
use crate::ids::CALDERA_LAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Caldera Lake: This land enters tapped.
// {T}: Add {C}.
// {T}: Add {U} or {R}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(CALDERA_LAKE, "Caldera Lake")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Blue, ManaType::Red]))
}
