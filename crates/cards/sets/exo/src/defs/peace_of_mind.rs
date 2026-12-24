use crate::helpers::*;
use crate::ids::PEACE_OF_MIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Peace of Mind: {W}, Discard a card: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PEACE_OF_MIND, "Peace of Mind", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::DiscardCard],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{W}, Discard a card: You gain 3 life."),
    )
}
