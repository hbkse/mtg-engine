use crate::ids::TEL_JILAD_ARCHERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Tel-Jilad Archers: Reach (This creature can block creatures with flying.)
// Protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEL_JILAD_ARCHERS,
        "Tel-Jilad Archers",
        "{4}{G}",
        &["Elf", "Archer"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
}
