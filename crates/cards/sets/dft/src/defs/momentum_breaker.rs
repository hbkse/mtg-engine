use crate::helpers::*;
use crate::ids::MOMENTUM_BREAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Momentum Breaker: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this enchantment enters, each opponent sacrifices a creature or Vehicle of their choice. Each opponent who can't discards a card.
// {2}, Sacrifice this enchantment: You gain life equal to your speed.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOMENTUM_BREAKER, "Momentum Breaker", "{1}{B}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(creature_or_vehicle().controlled_by_that_player()),
                        n: 1,
                    },
                    Effect::PlayerSacrifices {
                        player: PlayerRef::ThatPlayer,
                        filter: creature_or_vehicle(),
                        count: Amount::Fixed(1),
                    },
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    },
                )),
            })
            .with_text("When this enchantment enters, each opponent sacrifices a creature or Vehicle of their choice. Each opponent who can't discards a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Speed(PlayerRef::Controller),
                },
            )
            .with_text("{2}, Sacrifice this enchantment: You gain life equal to your speed."),
        )
}
