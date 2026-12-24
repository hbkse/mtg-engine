use crate::ids::ENEMY_OF_THE_GUILDPACT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Enemy of the Guildpact: Protection from multicolored
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENEMY_OF_THE_GUILDPACT,
        "Enemy of the Guildpact",
        "{4}{B}",
        &["Spirit"],
        4,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
}
