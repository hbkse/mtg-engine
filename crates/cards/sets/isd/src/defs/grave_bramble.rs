use crate::ids::GRAVE_BRAMBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Grave Bramble: Defender, protection from Zombies
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVE_BRAMBLE,
        "Grave Bramble",
        "{1}{G}{G}",
        &["Plant"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Zombie"),
    ))
}
