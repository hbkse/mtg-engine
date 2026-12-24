use crate::helpers::*;
use crate::ids::AKROMAS_DEVOTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Akroma's Devoted: Cleric creatures have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROMAS_DEVOTED,
        "Akroma's Devoted",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .with_ability(Ability::grant(
        creatures_of_type("Cleric"),
        Keyword::Vigilance,
    ))
}
