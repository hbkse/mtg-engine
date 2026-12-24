use crate::helpers::*;
use crate::ids::TALISMAN_OF_DOMINANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Talisman of Dominance: {T}: Add {C}.
// {T}: Add {U} or {B}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_DOMINANCE, "Talisman of Dominance", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Blue, ManaType::Black]))
}
