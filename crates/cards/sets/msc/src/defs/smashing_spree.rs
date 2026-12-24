use crate::helpers::*;
use crate::ids::SMASHING_SPREE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smashing Spree: Target attacking creature gets +3/+3 and gains trample until end of turn. (It can deal excess combat damage to the player it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMASHING_SPREE, "Smashing Spree", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        pump_and_grant(0, 3, 3, Trample),
    )
}
