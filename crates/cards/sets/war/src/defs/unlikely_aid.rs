use crate::helpers::*;
use crate::ids::UNLIKELY_AID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Unlikely Aid: Target creature gets +2/+0 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNLIKELY_AID, "Unlikely Aid", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 0, Keyword::Indestructible),
    )
}
