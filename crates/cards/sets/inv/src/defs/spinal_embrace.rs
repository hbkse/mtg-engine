use crate::helpers::*;
use crate::ids::SPINAL_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spinal Embrace: Cast this spell only during combat.
// Untap target creature you don't control and gain control of it. It gains haste until end of turn. At the beginning of the next end step, sacrifice it. If you do, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPINAL_EMBRACE, "Spinal Embrace", "{3}{U}{U}{B}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                at_next_end_step(Effect::seq(vec![
                    Effect::sacrifice(Objects::Target(0)),
                    Effect::If {
                        condition: Condition::YouSacrificedThisWay,
                        // Its toughness as it last existed (608.2h).
                        then: Box::new(Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Toughness,
                            },
                        }),
                        otherwise: None,
                    },
                ])),
            ]),
        )
}
