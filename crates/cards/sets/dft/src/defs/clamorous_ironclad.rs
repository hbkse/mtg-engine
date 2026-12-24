use crate::ids::CLAMOROUS_IRONCLAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Clamorous Ironclad: Menace (This creature can't be blocked except by two or more creatures.)
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
// Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLAMOROUS_IRONCLAD, "Clamorous Ironclad", "{3}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 3)
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::crew(3))
        .with_ability(Ability::cycling("{R}"))
}
