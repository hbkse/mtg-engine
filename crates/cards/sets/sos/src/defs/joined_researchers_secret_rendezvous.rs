use crate::helpers::*;
use crate::ids::JOINED_RESEARCHERS_SECRET_RENDEZVOUS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Joined Researchers: First strike
// At the beginning of each end step, if an opponent has more cards in hand than you, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Secret Rendezvous: You and target opponent each draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOINED_RESEARCHERS_SECRET_RENDEZVOUS,
        "Joined Researchers",
        "{1}{W}",
        &["Human", "Cleric", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(ObjectFilter::card_in_hand().controlled_by_that_player())),
                        Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of each end step, if an opponent has more cards in hand than you, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(JOINED_RESEARCHERS_SECRET_RENDEZVOUS, "Secret Rendezvous", "{1}{W}{W}").spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            ]),
        ),
    )
}
