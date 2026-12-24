use crate::helpers::*;
use crate::ids::TAINTED_ISLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Tainted Isle: {T}: Add {C}.
// {T}: Add {U} or {B}. Activate only if you control a Swamp.
pub fn card() -> CardDefinition {
    CardDefinition::land(TAINTED_ISLE, "Tainted Isle")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(with_a_swamp([ManaType::Blue, ManaType::Black]))
}
