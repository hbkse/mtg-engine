use crate::ids::SALT_ROAD_PATROL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Salt Road Patrol: Outlast {1}{W} ({1}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALT_ROAD_PATROL,
        "Salt Road Patrol",
        "{3}{W}",
        &["Human", "Scout"],
        2,
        5,
    )
    .with_ability(Ability::outlast("{1}{W}"))
}
