use crate::ids::TEL_JILAD_CHOSEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Tel-Jilad Chosen: Protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEL_JILAD_CHOSEN,
        "Tel-Jilad Chosen",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
}
