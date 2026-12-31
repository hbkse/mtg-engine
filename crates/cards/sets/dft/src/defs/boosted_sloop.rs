use crate::helpers::*;
use crate::ids::BOOSTED_SLOOP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Boosted Sloop: Menace
// Whenever you attack, draw a card, then discard a card.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOSTED_SLOOP, "Boosted Sloop", "{1}{U}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                draw_then_discard(1, 1),
            )
            .with_text("Whenever you attack, draw a card, then discard a card."),
        )
        .with_ability(Ability::crew(1))
}
