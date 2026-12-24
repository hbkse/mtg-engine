use crate::ids::PROTECTION_RACKET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};

// Protection Racket: At the beginning of your upkeep, repeat the following process for each opponent in turn order. Reveal the top card of your library. That player may pay life equal to that card's mana value. If they do, exile that card. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROTECTION_RACKET, "Protection Racket", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::reveal_top(Amount::Fixed(1)).named("revealed"),
                    // A card was revealed.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("revealed"),
                            n: 1,
                        },
                        Effect::PayOrElse {
                            payer: PlayerRef::ThatPlayer,
                            // Rule 119.4b: 0 life can always be paid.
                            cost: ResolutionCost::Life {
                                amount: Amount::Quantity {
                                    of: Objects::named("revealed"),
                                    what: Quantity::ManaValue,
                                },
                            },
                            then: Some(Box::new(Effect::exile(Objects::named("revealed")))),
                            otherwise: Some(Box::new(Effect::ReturnToHand(Objects::named(
                                "revealed",
                            )))),
                        },
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, repeat the following process for each opponent in turn order. Reveal the top card of your library. That player may pay life equal to that card's mana value. If they do, exile that card. Otherwise, put it into your hand."),
    )
}
