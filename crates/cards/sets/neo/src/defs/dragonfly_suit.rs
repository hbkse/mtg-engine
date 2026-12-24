use crate::ids::DRAGONFLY_SUIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Dragonfly Suit: Flying
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONFLY_SUIT, "Dragonfly Suit", "{2}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::crew(1))
}
