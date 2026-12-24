use crate::ids::KITSUNE_RIFTWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Kitsune Riftwalker: Protection from Spirits and from Arcane
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_RIFTWALKER,
        "Kitsune Riftwalker",
        "{1}{W}{W}",
        &["Fox", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Spirit"),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Arcane"),
    ))
}
