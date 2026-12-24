use crate::helpers::*;
use crate::ids::ECHOING_TRUTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Echoing Truth: Return target nonland permanent and all other permanents with the same name as that permanent to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ECHOING_TRUTH, "Echoing Truth", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::ReturnToHand(target_and_namesakes(ObjectFilter::permanent())),
    )
}
