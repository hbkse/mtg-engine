use crate::ids::RUMMAGING_GOBLIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rummaging Goblin: {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMMAGING_GOBLIN,
        "Rummaging Goblin",
        "{2}{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
}
