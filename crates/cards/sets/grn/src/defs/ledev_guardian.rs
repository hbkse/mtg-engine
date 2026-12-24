use crate::ids::LEDEV_GUARDIAN;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;

// Ledev Guardian: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEDEV_GUARDIAN,
        "Ledev Guardian",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_keywords(&[Convoke])
}
