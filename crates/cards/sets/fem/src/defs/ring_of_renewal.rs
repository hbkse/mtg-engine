use crate::helpers::*;
use crate::ids::RING_OF_RENEWAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ring of Renewal: {5}, {T}: Discard a card at random, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_RENEWAL, "Ring of Renewal", "{5}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::draw(2),
            ]),
        )
        .with_text("{5}, {T}: Discard a card at random, then draw two cards."),
    )
}
