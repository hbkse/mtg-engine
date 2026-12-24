use crate::helpers::*;
use crate::ids::DISTORTING_WAKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Distorting Wake: Return X target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTORTING_WAKE, "Distorting Wake", "{X}{U}{U}{U}").spell(
        // Rule 601.2c: exactly X targets.
        vec![TargetSpec::object(nonland_permanent()).exactly(Amount::X)],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
