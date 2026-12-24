use crate::helpers::*;
use crate::ids::LIGHT_THE_WAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Light the Way: Choose one —
// • Put a +1/+1 counter on target creature or Vehicle. Untap it.
// • Return target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHT_THE_WAY, "Light the Way", "{W}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_vehicle())],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::Untap(Objects::Target(0)),
            ]),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
