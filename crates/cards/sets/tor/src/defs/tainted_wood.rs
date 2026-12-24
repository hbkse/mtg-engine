use crate::helpers::*;
use crate::ids::TAINTED_WOOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Tainted Wood: {T}: Add {C}.
// {T}: Add {B} or {G}. Activate only if you control a Swamp.
pub fn card() -> CardDefinition {
    CardDefinition::land(TAINTED_WOOD, "Tainted Wood")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(with_a_swamp([ManaType::Black, ManaType::Green]))
}
