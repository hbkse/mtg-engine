use crate::helpers::*;
use crate::ids::DESOLATE_MIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Desolate Mire: {1}, {T}: Add {W}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DESOLATE_MIRE, "Desolate Mire")
        .with_ability(one_and_tap_for(ManaType::White, ManaType::Black))
}
