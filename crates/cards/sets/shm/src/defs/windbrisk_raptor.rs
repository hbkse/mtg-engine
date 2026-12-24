use crate::helpers::*;
use crate::ids::WINDBRISK_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Windbrisk Raptor: Flying
// Attacking creatures you control have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDBRISK_RAPTOR,
        "Windbrisk Raptor",
        "{5}{W}{W}",
        &["Bird"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::grant(
        creatures_you_control().attacking(),
        Keyword::Lifelink,
    ))
}
