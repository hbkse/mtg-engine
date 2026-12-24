use crate::ids::GUARDIAN_OF_THE_GUILDPACT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guardian of the Guildpact: Protection from monocolored
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_THE_GUILDPACT,
        "Guardian of the Guildpact",
        "{3}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).monocolored(),
    ))
}
