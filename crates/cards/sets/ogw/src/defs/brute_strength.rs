use crate::helpers::*;
use crate::ids::BRUTE_STRENGTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Brute Strength: Target creature gets +3/+1 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRUTE_STRENGTH, "Brute Strength", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        pump_and_grant(0, 3, 1, Keyword::Trample),
    )
}
