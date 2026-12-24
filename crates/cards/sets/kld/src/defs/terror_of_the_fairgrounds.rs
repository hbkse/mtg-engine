use crate::ids::TERROR_OF_THE_FAIRGROUNDS;
use mtg_engine_core::card::CardDefinition;

// Terror of the Fairgrounds:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERROR_OF_THE_FAIRGROUNDS,
        "Terror of the Fairgrounds",
        "{3}{R}",
        &["Gremlin"],
        5,
        2,
    )
}
