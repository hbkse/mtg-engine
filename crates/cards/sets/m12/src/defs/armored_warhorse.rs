use crate::ids::ARMORED_WARHORSE;
use mtg_engine_core::card::CardDefinition;

// Armored Warhorse: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_WARHORSE,
        "Armored Warhorse",
        "{W}{W}",
        &["Horse"],
        2,
        3,
    )
}
