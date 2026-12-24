use crate::ids::PATIENT_INSTRUCTOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Patient Instructor: Vigilance
// When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATIENT_INSTRUCTOR,
        "Patient Instructor",
        "{2}{W/U}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::recruit()).with_text("When this creature enters, recruit."),
    )
}
