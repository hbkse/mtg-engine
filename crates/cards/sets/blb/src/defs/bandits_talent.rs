use crate::helpers::*;
use crate::ids::BANDITS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Bandit's Talent: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, each opponent discards two cards unless they discard a nonland card.
// {B}: Level 2
// At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 2 life.
// {3}{B}: Level 3
// At the beginning of your draw step, draw an additional card for each opponent who has one or fewer cards in hand.
pub fn card() -> CardDefinition {
    let hand_of_that_player =
        || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer));
    CardDefinition::class(BANDITS_TALENT, "Bandit's Talent", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::DiscardMatching {
                            filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                        },
                        then: None,
                        otherwise: Some(Box::new(discard_for(2, PlayerRef::ThatPlayer))),
                    }),
                },
            )
            .with_text("When this Class enters, each opponent discards two cards unless they discard a nonland card."),
        )
        .class_level(
            2,
            "{B}",
            vec![
                // Rule 603.4: an intervening "if".
                Ability::triggered_if(
                    Trigger::step_begins(Step::Upkeep, Who::Opponent),
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_hand()
                                .owned_by(ControllerFilter::TriggeringPlayer),
                        ),
                        n: 2,
                    })),
                    vec![],
                    lose(2, PlayerRef::Triggering),
                )
                .with_text("At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 2 life."),
            ],
        )
        .class_level(
            3,
            "{3}{B}",
            vec![
                Ability::triggered(
                    Trigger::step_begins(Step::Draw, Who::You),
                    vec![],
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::CountPlayers {
                            players: PlayerRef::EachOpponent,
                            condition: Box::new(Condition::Not(Box::new(
                                Condition::AmountAtLeast {
                                    amount: hand_of_that_player(),
                                    n: 2,
                                },
                            ))),
                        },
                    },
                )
                .with_text("At the beginning of your draw step, draw an additional card for each opponent who has one or fewer cards in hand."),
            ],
        )
}
