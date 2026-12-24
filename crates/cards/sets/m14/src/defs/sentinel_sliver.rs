use crate::helpers::*;
use crate::ids::SENTINEL_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;

// Sentinel Sliver: Sliver creatures you control have vigilance. (Attacking doesn't cause them to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINEL_SLIVER,
        "Sentinel Sliver",
        "{1}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Sliver"),
        Vigilance,
    ))
}
