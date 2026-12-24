use crate::ids::LOST_IN_THE_MIST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lost in the Mist: Counter target spell. Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOST_IN_THE_MIST, "Lost in the Mist", "{3}{U}{U}").spell(
        vec![
            TargetSpec::spell(),
            TargetSpec::object(ObjectFilter::permanent()),
        ],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
