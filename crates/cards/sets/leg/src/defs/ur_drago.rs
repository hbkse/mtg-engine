use crate::ids::UR_DRAGO;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Ur-Drago: First strike
// Creatures with swampwalk can be blocked as though they didn't have swampwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UR_DRAGO,
        "Ur-Drago",
        "{3}{U}{U}{B}{B}",
        &["Elemental"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Swampwalk),
    ))
}
