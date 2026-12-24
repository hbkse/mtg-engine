use crate::ids::WASP_LANCER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wasp Lancer: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WASP_LANCER,
        "Wasp Lancer",
        "{U/B}{U/B}{U/B}",
        &["Faerie", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
