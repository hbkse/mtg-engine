use crate::ids::ELITE_INQUISITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elite Inquisitor: First strike, vigilance
// Protection from Vampires, from Werewolves, and from Zombies
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_INQUISITOR,
        "Elite Inquisitor",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Vampire"),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Werewolf"),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Zombie"),
    ))
}
