use crate::helpers::*;
use crate::ids::CINDER_MARSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Cinder Marsh: {T}: Add {C}.
// {T}: Add {B} or {R}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(CINDER_MARSH, "Cinder Marsh")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(slow_untap_land_mana([ManaType::Black, ManaType::Red]))
}
