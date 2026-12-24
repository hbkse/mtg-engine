use crate::helpers::*;
use crate::ids::TALISMAN_OF_UNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Talisman of Unity: {T}: Add {C}.
// {T}: Add {G} or {W}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_UNITY, "Talisman of Unity", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Green, ManaType::White]))
}
