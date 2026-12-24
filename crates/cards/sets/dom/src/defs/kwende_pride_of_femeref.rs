use crate::helpers::*;
use crate::ids::KWENDE_PRIDE_OF_FEMEREF;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Kwende, Pride of Femeref: Double strike
// Creatures you control with first strike have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KWENDE_PRIDE_OF_FEMEREF,
        "Kwende, Pride of Femeref",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::grant(
        creatures_you_control().with_keyword(FirstStrike),
        DoubleStrike,
    ))
}
