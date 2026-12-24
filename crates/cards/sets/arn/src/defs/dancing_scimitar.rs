use crate::ids::DANCING_SCIMITAR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType};

// Dancing Scimitar: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANCING_SCIMITAR,
        "Dancing Scimitar",
        "{4}",
        &["Spirit"],
        1,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
}
