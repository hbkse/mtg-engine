use crate::helpers::*;
use crate::ids::FANATICAL_STRENGTH;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Fanatical Strength: Target creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FANATICAL_STRENGTH, "Fanatical Strength", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 3, Trample),
    )
}
