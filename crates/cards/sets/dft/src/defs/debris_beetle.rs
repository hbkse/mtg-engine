use crate::helpers::*;
use crate::ids::DEBRIS_BEETLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Debris Beetle: Trample
// When this Vehicle enters, each opponent loses 3 life and you gain 3 life.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEBRIS_BEETLE, "Debris Beetle", "{2}{B}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], drain(3)).with_text(
                "When this Vehicle enters, each opponent loses 3 life and you gain 3 life.",
            ),
        )
        .with_ability(Ability::crew(2))
}
