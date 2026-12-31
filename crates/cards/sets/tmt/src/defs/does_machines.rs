use crate::helpers::*;
use crate::ids::DOES_MACHINES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Does Machines: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, mill two cards, draw two cards, then discard two cards.
// {1}{U}: Level 2
// When this Class becomes level 2, return up to two target artifact cards from your graveyard to your hand.
// {4}{U}: Level 3
// At the beginning of combat on your turn, put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes a 0/0 Robot creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::class(DOES_MACHINES, "Does Machines", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                    draw_then_discard(2, 2),
                ]),
            )
            .with_text("When this Class enters, mill two cards, draw two cards, then discard two cards."),
        )
        .class_level(
            2,
            "{1}{U}",
            vec![Ability::triggered(
                Trigger::this_class_becomes_level(2),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Artifact),
                )
                .up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this Class becomes level 2, return up to two target artifact cards from your graveyard to your hand.")],
        )
        .class_level(
            3,
            "{4}{U}",
            vec![Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(3),
                    },
                    becomes_creature_if_not(Objects::Target(0), "Robot"),
                ]),
            )
            .with_text("At the beginning of combat on your turn, put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes a 0/0 Robot creature in addition to its other types.")],
        )
}
