use crate::ids::THICKET_CRASHER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thicket Crasher: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Other Elementals you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THICKET_CRASHER,
        "Thicket Crasher",
        "{3}{G}",
        &["Elemental", "Rhino"],
        4,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Elemental")
            .other()
            .you_control(),
        Trample,
    ))
}
