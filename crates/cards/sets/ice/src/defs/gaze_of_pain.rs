use crate::helpers::*;
use crate::ids::GAZE_OF_PAIN;
use mtg_engine_core::ability::{Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Gaze of Pain: Until end of turn, whenever a creature you control attacks and isn't blocked, you may choose to have it deal damage equal to its power to a target creature. If you do, it assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAZE_OF_PAIN, "Gaze of Pain", "{1}{B}").spell(
        // Rules 603.3d / 603.7a: each time, a target of its own.
        vec![],
        Effect::delayed_targeting(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::AttacksAndIsntBlocked(
                creatures_you_control(),
            ))),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                    },
                    Effect::restrict(Objects::Triggering, Restriction::AssignsNoCombatDamage),
                ])),
            },
        ),
    )
}
