use crate::ids::MAD_PROPHET;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mad Prophet: Haste
// {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAD_PROPHET,
        "Mad Prophet",
        "{3}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
}
