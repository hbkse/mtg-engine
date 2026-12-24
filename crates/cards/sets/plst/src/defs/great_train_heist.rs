use crate::helpers::*;
use crate::ids::GREAT_TRAIN_HEIST;
use crate::token_ids;
use mtg_engine_core::ability::{DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Great Train Heist: Spree (Choose one or more additional costs.)
// + {2}{R} — Untap all creatures you control. If it's your combat phase, there is an additional combat phase after this phase.
// + {2} — Creatures you control get +1/+0 and gain first strike until end of turn.
// + {R} — Choose target opponent. Whenever a creature you control deals combat damage to that player this turn, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    // "Whenever a creature you control deals combat damage to that player
    // this turn": the opponent is target 0, fixed as the delayed trigger
    // is created (603.7c).
    let to_that_player = match Trigger::deals_damage(
        ObjectFilter::creature().you_control(),
        Some(true),
        DamageRecipient::Player(Who::Any),
    ) {
        Trigger::On(f) => Trigger::On(f.with(EventPredicate::PlayerIs(PlayerRef::Target(0)))),
        _ => unreachable!(),
    };
    CardDefinition::instant(GREAT_TRAIN_HEIST, "Great Train Heist", "{R}").spree(vec![
        (
            "{2}{R}",
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                // Rule 500.8: "your combat phase" is a combat phase of your
                // turn.
                Effect::when(
                    Condition::All(vec![
                        Condition::YourTurn,
                        Condition::DuringCombat {
                            before_blockers: false,
                        },
                    ]),
                    Effect::additional_combat_phase(),
                ),
            ]),
        ),
        (
            "{2}",
            vec![],
            Effect::seq(vec![
                pump_all(creatures_you_control(), Amount::Fixed(1)),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::FirstStrike,
                ),
            ]),
        ),
        (
            "{R}",
            vec![TargetSpec::opponent()],
            Effect::Delayed {
                at: DelayedAt::WheneverThisTurn(Box::new(to_that_player)),
                effect: Box::new(Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("otj", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }),
                targets: vec![],
                this_turn: true,
            },
        ),
    ])
}
