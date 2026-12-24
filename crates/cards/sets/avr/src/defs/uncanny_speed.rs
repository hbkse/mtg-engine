use crate::helpers::*;
use crate::ids::UNCANNY_SPEED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Uncanny Speed: Target creature gets +3/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNCANNY_SPEED, "Uncanny Speed", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 0, Keyword::Haste),
    )
}
