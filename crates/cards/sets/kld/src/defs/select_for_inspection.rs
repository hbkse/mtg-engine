use crate::ids::SELECT_FOR_INSPECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Select for Inspection: Return target tapped creature to its owner's hand. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SELECT_FOR_INSPECTION, "Select for Inspection", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::scry(1),
        ]),
    )
}
