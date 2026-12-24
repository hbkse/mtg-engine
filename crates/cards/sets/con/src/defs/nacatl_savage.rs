use crate::ids::NACATL_SAVAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Nacatl Savage: Protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NACATL_SAVAGE,
        "Nacatl Savage",
        "{1}{G}",
        &["Cat", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
}
