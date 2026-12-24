use crate::helpers::*;
use crate::ids::RHOX_PIKEMASTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Rhox Pikemaster: First strike (This creature deals combat damage before creatures without first strike.)
// Other Soldier creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_PIKEMASTER,
        "Rhox Pikemaster",
        "{2}{W}{W}",
        &["Rhino", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Soldier").other(),
        FirstStrike,
    ))
}
