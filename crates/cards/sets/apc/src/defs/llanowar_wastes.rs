use crate::helpers::*;
use crate::ids::LLANOWAR_WASTES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Llanowar Wastes: {T}: Add {C}.
// {T}: Add {B} or {G}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(LLANOWAR_WASTES, "Llanowar Wastes")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Black, Green]))
}
