use crate::ids::AETHER_TRADEWINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aether Tradewinds: Return target permanent you control and target permanent you don't control to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHER_TRADEWINDS, "Aether Tradewinds", "{2}{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().you_control()),
            TargetSpec::object(ObjectFilter::permanent().opponent_controls()),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
