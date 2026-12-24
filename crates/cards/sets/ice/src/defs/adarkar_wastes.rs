use crate::helpers::*;
use crate::ids::ADARKAR_WASTES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Adarkar Wastes: {T}: Add {C}.
// {T}: Add {W} or {U}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(ADARKAR_WASTES, "Adarkar Wastes")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([White, Blue]))
}
