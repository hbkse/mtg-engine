use crate::helpers::*;
use crate::ids::SALT_FLATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Salt Flats: This land enters tapped.
// {T}: Add {C}.
// {T}: Add {W} or {B}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(SALT_FLATS, "Salt Flats")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::White, ManaType::Black]))
}
