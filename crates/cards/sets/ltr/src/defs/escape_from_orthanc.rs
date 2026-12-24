use crate::helpers::*;
use crate::ids::ESCAPE_FROM_ORTHANC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Escape from Orthanc: Target creature gets +1/+3 and gains flying until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESCAPE_FROM_ORTHANC, "Escape from Orthanc", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 3, Keyword::Flying),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
