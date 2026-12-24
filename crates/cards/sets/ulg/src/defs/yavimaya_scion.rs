use crate::ids::YAVIMAYA_SCION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Yavimaya Scion: Protection from artifacts
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_SCION,
        "Yavimaya Scion",
        "{4}{G}",
        &["Treefolk"],
        4,
        4,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
}
