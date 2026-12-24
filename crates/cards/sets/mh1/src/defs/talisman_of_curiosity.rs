use crate::helpers::*;
use crate::ids::TALISMAN_OF_CURIOSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Talisman of Curiosity: {T}: Add {C}.
// {T}: Add {G} or {U}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_CURIOSITY, "Talisman of Curiosity", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Green, ManaType::Blue]))
}
