use crate::helpers::*;
use crate::ids::ROOTWATER_DEPTHS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rootwater Depths: {T}: Add {C}.
// {T}: Add {U} or {B}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROOTWATER_DEPTHS, "Rootwater Depths")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(slow_untap_land_mana([ManaType::Blue, ManaType::Black]))
}
