use crate::helpers::*;
use crate::ids::TAINTED_PEAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Tainted Peak: {T}: Add {C}.
// {T}: Add {B} or {R}. Activate only if you control a Swamp.
pub fn card() -> CardDefinition {
    CardDefinition::land(TAINTED_PEAK, "Tainted Peak")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(with_a_swamp([ManaType::Black, ManaType::Red]))
}
