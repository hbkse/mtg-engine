use crate::ids::JAGWASP_SWARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Jagwasp Swarm: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(JAGWASP_SWARM, "Jagwasp Swarm", "{3}{B}", &["Insect"], 3, 2)
        .with_keywords(&[Keyword::Flying])
}
