use crate::ids::PORCELAIN_LEGIONNAIRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Porcelain Legionnaire: ({W/P} can be paid with either {W} or 2 life.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PORCELAIN_LEGIONNAIRE,
        "Porcelain Legionnaire",
        "{2}{W/P}",
        &["Phyrexian", "Soldier"],
        3,
        1,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_keywords(&[Keyword::FirstStrike])
}
