use crate::ids::CERODON_YEARLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Cerodon Yearling: Vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CERODON_YEARLING,
        "Cerodon Yearling",
        "{R}{W}",
        &["Beast"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
}
