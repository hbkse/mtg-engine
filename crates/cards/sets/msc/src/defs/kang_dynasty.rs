use crate::helpers::*;
use crate::ids::KANG_DYNASTY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Kang Dynasty: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — For each opponent, tap up to one target creature that player controls. Goad those creatures. Until your next turn, whenever any of those creatures deals combat damage to a player, draw a card.
// III — Target creature you control gets +1/+1 until end of turn for each card in your hand and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(KANG_DYNASTY, "Kang Dynasty", "{3}{U}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                // One opponent, so one creature.
                vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(1))],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::goad(Objects::Target(0)),
                    // Rule 603.7c: the target, fixed as the delayed trigger
                    // is created.
                    Effect::Delayed {
                        at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::On(
                            EventFilter::new(EventKind::DamageDealt)
                                .source(ObjectFilter::permanent().with(Predicate::IsTarget(0)))
                                .by(Who::Any)
                                .with(EventPredicate::Combat(true)),
                        ))),
                        effect: Box::new(Effect::draw(1)),
                        targets: vec![],
                        this_turn: false,
                    },
                ]),
            )
            .with_text("I, II — For each opponent, tap up to one target creature that player controls. Goad those creatures. Until your next turn, whenever any of those creatures deals combat damage to a player, draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: cards_in_your_hand(),
                        toughness: cards_in_your_hand(),
                    },
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("III — Target creature you control gets +1/+1 until end of turn for each card in your hand and can't be blocked this turn."),
        )
}
