use crate::ids::NARROW_ESCAPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Narrow Escape: Return target permanent you control to its owner's hand. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NARROW_ESCAPE, "Narrow Escape", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
