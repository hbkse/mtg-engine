use crate::helpers::*;
use crate::ids::OWL_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Owl Familiar: Flying
// When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWL_FAMILIAR, "Owl Familiar", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], loot())
                .with_text("When this creature enters, draw a card, then discard a card."),
        )
}
