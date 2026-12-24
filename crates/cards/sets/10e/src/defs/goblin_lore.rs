use crate::ids::GOBLIN_LORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Goblin Lore: Draw four cards, then discard three cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_LORE, "Goblin Lore", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        ]),
    )
}
