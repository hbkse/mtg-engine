use crate::helpers::*;
use crate::ids::DROWNED_RUSALKA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Drowned Rusalka: {U}, Sacrifice a creature: Discard a card, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROWNED_RUSALKA, "Drowned Rusalka", "{U}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                    Effect::draw(1),
                ]),
            )
            .with_text("{U}, Sacrifice a creature: Discard a card, then draw a card."),
        )
}
