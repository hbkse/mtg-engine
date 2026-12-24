use crate::helpers::*;
use crate::ids::BATTLEFIELD_FORGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Battlefield Forge: {T}: Add {C}.
// {T}: Add {R} or {W}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(BATTLEFIELD_FORGE, "Battlefield Forge")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Red, White]))
}
