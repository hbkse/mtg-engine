use crate::helpers::*;
use crate::ids::SERRAS_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Serra's Guardian: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Vigilance (Attacking doesn't cause this creature to tap.)
// Other creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRAS_GUARDIAN,
        "Serra's Guardian",
        "{4}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::grant(creatures_you_control().other(), Vigilance))
}
