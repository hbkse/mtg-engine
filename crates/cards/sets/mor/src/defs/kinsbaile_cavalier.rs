use crate::helpers::*;
use crate::ids::KINSBAILE_CAVALIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Kinsbaile Cavalier: Knight creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_CAVALIER,
        "Kinsbaile Cavalier",
        "{3}{W}",
        &["Kithkin", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Knight"),
        Keyword::DoubleStrike,
    ))
}
