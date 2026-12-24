use crate::helpers::*;
use crate::ids::COURT_OF_AMBITION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};

// Court of Ambition: When this enchantment enters, you become the monarch.
// At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If you're the monarch, instead each opponent loses 6 life unless they discard two cards.
pub fn card() -> CardDefinition {
    let unless_they_discard = |life: i32, count: u32| Effect::PayOrElse {
        payer: PlayerRef::EachOpponent,
        cost: ResolutionCost::Discard { count },
        then: None,
        otherwise: Some(Box::new(lose(life, PlayerRef::EachOpponent))),
    };
    CardDefinition::enchantment(COURT_OF_AMBITION, "Court of Ambition", "{2}{B}{B}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // "Instead" is settled as the ability resolves.
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    unless_they_discard(6, 2),
                    unless_they_discard(3, 1),
                ),
            )
            .with_text("At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If you're the monarch, instead each opponent loses 6 life unless they discard two cards."),
        )
}
