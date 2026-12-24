use crate::helpers::*;
use crate::ids::CAVES_OF_KOILOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Caves of Koilos: {T}: Add {C}.
// {T}: Add {W} or {B}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(CAVES_OF_KOILOS, "Caves of Koilos")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([White, Black]))
}
