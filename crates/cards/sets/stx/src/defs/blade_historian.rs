use crate::helpers::*;
use crate::ids::BLADE_HISTORIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Blade Historian: Attacking creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_HISTORIAN,
        "Blade Historian",
        "{R/W}{R/W}{R/W}{R/W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::grant(
        creatures_you_control().attacking(),
        Keyword::DoubleStrike,
    ))
}
