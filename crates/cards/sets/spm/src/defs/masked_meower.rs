use crate::ids::MASKED_MEOWER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Masked Meower: Haste
// Discard a card, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASKED_MEOWER,
        "Masked Meower",
        "{R}",
        &["Spider", "Cat", "Hero"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard, Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("Discard a card, Sacrifice this creature: Draw a card."),
    )
}
