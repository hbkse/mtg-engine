use crate::helpers::*;
use crate::ids::THE_THEORIST_JACE_BELEREN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Theorist, Jace Beleren: At the beginning of each opponent's draw step, you draw a card. +1: Create a 1/1 blue Illusion creature token. −2: For each opponent, return up to one target artifact or creature that player controls to its owner's hand. −6: Draw three cards. Then put X +1/+1 counters on each creature you control, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        THE_THEORIST_JACE_BELEREN,
        "The Theorist, Jace Beleren",
        "{2}{U}{U}",
        "Jace",
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Opponent),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of each opponent's draw step, you draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(
                token("fra", token_ids::ILLUSION_1_1_BLUE),
                1,
            ),
        )
        .with_text("+1: Create a 1/1 blue Illusion creature token."),
    )
    .with_ability(
        // Two players: the one opponent's artifact or creature.
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(artifact_or_creature())
                .opponent_controls()
                .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−2: For each opponent, return up to one target artifact or creature that player controls to its owner's hand."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::creature().you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(ObjectFilter::card_in_hand().you_control()),
                },
            ]),
        )
        .with_text("−6: Draw three cards. Then put X +1/+1 counters on each creature you control, where X is the number of cards in your hand."),
    )
}
