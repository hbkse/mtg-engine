use crate::ids::NIMBUS_OF_THE_ISLES;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Nimbus of the Isles: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBUS_OF_THE_ISLES,
        "Nimbus of the Isles",
        "{4}{U}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Flying])
}
