use crate::helpers::*;
use crate::ids::AANG_AIR_NOMAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Aang, Air Nomad: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Vigilance (Attacking doesn't cause this creature to tap.)
// Other creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_AIR_NOMAD,
        "Aang, Air Nomad",
        "{3}{W}{W}",
        &["Human", "Avatar", "Ally"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Vigilance,
    ))
}
