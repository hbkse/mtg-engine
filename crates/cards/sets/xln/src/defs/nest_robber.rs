use crate::ids::NEST_ROBBER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nest Robber: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEST_ROBBER, "Nest Robber", "{1}{R}", &["Dinosaur"], 2, 1)
        .with_keywords(&[Keyword::Haste])
}
