use crate::helpers::*;
use crate::ids::MOSSFIRE_VALLEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Mossfire Valley: {1}, {T}: Add {R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOSSFIRE_VALLEY, "Mossfire Valley")
        .with_ability(one_and_tap_for(ManaType::Red, ManaType::Green))
}
