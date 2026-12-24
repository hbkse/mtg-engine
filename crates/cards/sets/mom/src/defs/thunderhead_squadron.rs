use crate::ids::THUNDERHEAD_SQUADRON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Thunderhead Squadron: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERHEAD_SQUADRON,
        "Thunderhead Squadron",
        "{5}{U}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying])
}
