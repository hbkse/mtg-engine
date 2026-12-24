use crate::helpers::*;
use crate::ids::MIGHTY_LEAP;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Mighty Leap: Target creature gets +2/+2 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHTY_LEAP, "Mighty Leap", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 2, 2, Flying),
    )
}
