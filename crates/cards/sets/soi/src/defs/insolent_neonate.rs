use crate::ids::INSOLENT_NEONATE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Insolent Neonate: Menace (This creature can't be blocked except by two or more creatures.)
// Discard a card, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSOLENT_NEONATE,
        "Insolent Neonate",
        "{R}",
        &["Vampire"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard, Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("Discard a card, Sacrifice this creature: Draw a card."),
    )
}
