use crate::ids::CONCLAVE_EQUENAUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Conclave Equenaut: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_EQUENAUT,
        "Conclave Equenaut",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying])
}
