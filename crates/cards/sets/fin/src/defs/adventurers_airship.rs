use crate::helpers::*;
use crate::ids::ADVENTURERS_AIRSHIP;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;

// Adventurer's Airship: Flying
// Whenever this Vehicle attacks, draw a card, then discard a card.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ADVENTURERS_AIRSHIP, "Adventurer's Airship", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], draw_then_discard(1, 1))
                .with_text("Whenever this Vehicle attacks, draw a card, then discard a card."),
        )
        .with_ability(Ability::crew(2))
}
