use crate::ids::EXPEDITION_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Expedition Raptor: Flying
// When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_RAPTOR,
        "Expedition Raptor",
        "{3}{W}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(2))
}
