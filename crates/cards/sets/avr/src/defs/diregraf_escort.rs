use crate::ids::DIREGRAF_ESCORT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Diregraf Escort: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have protection from Zombies.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIREGRAF_ESCORT,
        "Diregraf Escort",
        "{G}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Zombie"),
    )))
}
