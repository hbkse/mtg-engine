use crate::helpers::*;
use crate::ids::MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Mila, Crafty Companion: Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on each planeswalker you control.
// Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.
// // Lukka, Wayward Bonder: +1: You may discard a card. If you do, draw a card. If a creature card was discarded this way, draw two cards instead.
// −2: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next upkeep.
// −7: You get an emblem with "Whenever a creature you control enters, it deals damage equal to its power to any target."
pub fn card() -> CardDefinition {
    let planeswalkers = || {
        ObjectFilter::permanent()
            .with_type(CardType::Planeswalker)
            .you_control()
    };
    CardDefinition::creature(
        MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER,
        "Mila, Crafty Companion",
        "{1}{W}{W}",
        &["Fox"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::attacked(Who::Opponent).with(EventPredicate::ObjectsAtLeast {
                    filter: ObjectFilter::creature()
                        .with(Predicate::AttackingPlayer {
                            player: mtg_engine_core::target::ControllerFilter::You,
                            or_planeswalker: true,
                        })
                        .with(Predicate::Not(Box::new(Predicate::AttackingPlayer {
                            player: mtg_engine_core::target::ControllerFilter::You,
                            or_planeswalker: false,
                        }))),
                    n: 1,
                }),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(planeswalkers()),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on each planeswalker you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::permanent().you_control())
                    .by(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
    .with_modal_back_face(
        CardDefinition::planeswalker(
            MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER,
            "Lukka, Wayward Bonder",
            "{4}{R}{R}",
            "Lukka",
            5,
        )
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::if_else(
                        Condition::Matches {
                            what: Objects::named("paid"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                        },
                        Effect::draw(2),
                        Effect::draw(1),
                    ))),
                    otherwise: None,
                },
            )
            .with_text("+1: You may discard a card. If you do, draw a card. If a creature card was discarded this way, draw two cards instead."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                )],
                Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                    Effect::Continuous {
                        what: Objects::named("entered"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::Upkeep, Who::You))),
                        Effect::exile(Objects::named("entered")),
                    ),
                ]),
            )
            .with_text("−2: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next upkeep."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::enters(creatures_you_control()),
                        vec![TargetSpec::any_target()],
                        Effect::DealDamage {
                            from: Objects::Triggering,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::Power,
                            },
                        },
                    )
                    .with_text("Whenever a creature you control enters, it deals damage equal to its power to any target.")],
                },
            )
            .with_text("−7: You get an emblem with \"Whenever a creature you control enters, it deals damage equal to its power to any target.\""),
        ),
    )
}
