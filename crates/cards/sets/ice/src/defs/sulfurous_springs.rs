use crate::helpers::*;
use crate::ids::SULFUROUS_SPRINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sulfurous Springs: {T}: Add {C}.
// {T}: Add {B} or {R}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(SULFUROUS_SPRINGS, "Sulfurous Springs")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Black, Red]))
}
