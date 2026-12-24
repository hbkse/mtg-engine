use crate::ids::CRAZED_SKIRGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Crazed Skirge: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAZED_SKIRGE,
        "Crazed Skirge",
        "{3}{B}",
        &["Phyrexian", "Imp"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
