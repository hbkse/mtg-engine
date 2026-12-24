use crate::helpers::*;
use crate::ids::ECHOING_COURAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Echoing Courage: Target creature and all other creatures with the same name as that creature get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ECHOING_COURAGE, "Echoing Courage", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::pump(target_and_namesakes(ObjectFilter::creature()), 2, 2),
    )
}
