use crate::helpers::*;
use crate::ids::SEAFLOOR_DEBRIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Seafloor Debris: This land enters tapped.
// {T}: Add {U}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEAFLOOR_DEBRIS, "Seafloor Debris")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(sacrifice_for_any_color())
}
