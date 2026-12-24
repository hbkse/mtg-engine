use crate::helpers::*;
use crate::ids::SUNSCORCHED_DIVIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Sunscorched Divide: {1}, {T}: Add {R}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNSCORCHED_DIVIDE, "Sunscorched Divide")
        .with_ability(one_and_tap_for(ManaType::Red, ManaType::White))
}
