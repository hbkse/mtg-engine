use crate::helpers::*;
use crate::ids::AETHER_SYPHON;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Aether Syphon: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {2}, {T}: Draw a card.
// Max speed — Whenever you draw a card, each opponent mills two cards. (Each opponent puts the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHER_SYPHON, "Aether Syphon", "{1}{U}{U}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{2}, {T}: Draw a card."),
        )
        .with_ability(Ability::max_speed(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![],
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("Max speed — Whenever you draw a card, each opponent mills two cards."),
        ))
}
