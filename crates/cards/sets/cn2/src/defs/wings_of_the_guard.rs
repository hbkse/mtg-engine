use crate::ids::WINGS_OF_THE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Wings of the Guard: Flying
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGS_OF_THE_GUARD,
        "Wings of the Guard",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::melee())
}
