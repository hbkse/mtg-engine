use crate::ids::BRUTE_SUIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Brute Suit: Vigilance
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRUTE_SUIT, "Brute Suit", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::crew(1))
}
