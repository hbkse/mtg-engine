use crate::helpers::*;
use crate::ids::TALISMAN_OF_RESILIENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Talisman of Resilience: {T}: Add {C}.
// {T}: Add {B} or {G}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_RESILIENCE, "Talisman of Resilience", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Black, ManaType::Green]))
}
