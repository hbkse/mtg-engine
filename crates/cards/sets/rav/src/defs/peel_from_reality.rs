use crate::ids::PEEL_FROM_REALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peel from Reality: Return target creature you control and target creature you don't control to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEEL_FROM_REALITY, "Peel from Reality", "{1}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
