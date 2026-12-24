use crate::ids::TEL_JILAD_FALLEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Tel-Jilad Fallen: Protection from artifacts
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEL_JILAD_FALLEN,
        "Tel-Jilad Fallen",
        "{2}{G}{G}",
        &["Phyrexian", "Elf", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
    .with_keywords(&[Keyword::Infect])
}
