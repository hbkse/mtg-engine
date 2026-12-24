use crate::helpers::*;
use crate::ids::RUSH_OF_ADRENALINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Rush of Adrenaline: Target creature gets +2/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSH_OF_ADRENALINE, "Rush of Adrenaline", "{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 1, Keyword::Trample),
    )
}
