use crate::helpers::*;
use crate::ids::FATEHOLD_CHRONOLOGIST_PEER_REVIEW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Fatehold Chronologist: Flying. This creature enters prepared.
// // Peer Review: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATEHOLD_CHRONOLOGIST_PEER_REVIEW,
        "Fatehold Chronologist",
        "{1}{W/U}",
        &["Bird", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(peer_review(FATEHOLD_CHRONOLOGIST_PEER_REVIEW))
}
