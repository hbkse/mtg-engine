use crate::ids::FATEFUL_SHOWDOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fateful Showdown: Fateful Showdown deals damage to any target equal to the number of cards in your hand. Discard all the cards in your hand, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATEFUL_SHOWDOWN, "Fateful Showdown", "{2}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            // Rule 608.2h: the hand's size as it resolves.
            Effect::SetX(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                what: Aggregate::Count,
            }),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        ]),
    )
}
