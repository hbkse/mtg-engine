//! Builders the Portal, Portal Second Age, Portal Three Kingdoms and Starter
//! cards share.

use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::turn::Step;

/// "Activate only during your turn, before attackers are declared" (rules
/// 602.1b, 506.8a, 506.8d) on an activated ability.
pub fn before_attackers_on_your_turn(ability: Ability) -> Ability {
    activate_only(
        ability,
        Condition::All(vec![
            Condition::YourTurn,
            Condition::BeforeAttackersDeclared,
        ]),
    )
}

/// "Activate only during the declare attackers step and only if you've been
/// attacked this step" (rule 602.1b) on an activated ability.
pub fn if_attacked_this_step(ability: Ability) -> Ability {
    activate_only(ability, attacked_this_step())
}

/// "Cast this spell only during the declare attackers step and only if
/// you've been attacked this step" (rule 601.3).
pub fn cast_only_if_attacked_this_step() -> Ability {
    Ability::CastOnly(attacked_this_step())
}

/// During the declare attackers step, a player declared a creature as an
/// attacker attacking you (rule 508.6), not only your planeswalkers or
/// battles; one put onto the battlefield attacking isn't declared (508.4).
fn attacked_this_step() -> Condition {
    Condition::All(vec![
        Condition::DuringStep(Step::DeclareAttackers),
        Condition::Happened {
            event: EventFilter::attacked(Who::Any)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
            window: Window::ThisStep,
        },
    ])
}

/// "Each player may draw up to two cards. For each card less than two a
/// player draws this way, that player gains 2 life": each in APNAP order
/// (rule 101.4). What counts is what they drew, not what they chose to
/// draw (121.3: they may choose more than they can draw).
pub fn each_may_draw_two_or_gain_life() -> Effect {
    let draw = |n| Effect::DrawCards {
        player: PlayerRef::ThatPlayer,
        count: Amount::Fixed(n),
    };
    // Rule 608.2c: for the cards they did draw, however many they chose to.
    let drawn = Amount::CountEvents {
        event: EventFilter::drew(Who::Any).with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
        window: Window::ThisResolution,
    };
    let missing = Amount::Minus(Box::new(Amount::Fixed(2)), Box::new(drawn));
    Effect::seq(vec![
        // Rule 101.4: all choose before anyone draws.
        Effect::each_chooses(
            PlayerRef::EachPlayer,
            Effect::ChoiceOf([2, 1, 0].map(draw).to_vec()),
        ),
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::GainLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::Scaled(Box::new(missing), 2),
            }),
        },
    ])
}

fn activate_only(ability: Ability, condition: Condition) -> Ability {
    let Ability::Activated(mut ability) = ability else {
        panic!("an activation instruction is part of an activated ability");
    };
    ability.condition = Some(condition);
    Ability::Activated(ability)
}
