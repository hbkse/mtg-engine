use crate::helpers::*;
use crate::ids::SEMESTER_FORESEER_PEER_REVIEW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Semester Foreseer: This creature enters prepared. When this creature enters, surveil 1.
// // Peer Review: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEMESTER_FORESEER_PEER_REVIEW,
        "Semester Foreseer",
        "{3}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
    .with_prepare_spell(peer_review(SEMESTER_FORESEER_PEER_REVIEW))
}
