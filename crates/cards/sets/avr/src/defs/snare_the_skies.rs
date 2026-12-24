use crate::helpers::*;
use crate::ids::SNARE_THE_SKIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Snare the Skies: Target creature gets +1/+1 and gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNARE_THE_SKIES, "Snare the Skies", "{G}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 1, 1, Keyword::Reach),
    )
}
