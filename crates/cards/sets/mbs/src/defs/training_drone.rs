use crate::helpers::*;
use crate::ids::TRAINING_DRONE;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Training Drone: This creature can't attack or block unless it's equipped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAINING_DRONE, "Training Drone", "{3}", &["Drone"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(self_static(
            // Rule 301.5a: equipped = an Equipment is attached to it.
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().equipped(true),
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
}
