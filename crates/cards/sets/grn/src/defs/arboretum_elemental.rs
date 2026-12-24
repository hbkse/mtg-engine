use crate::ids::ARBORETUM_ELEMENTAL;
use mtg_engine_core::ability::Keyword::{Convoke, Hexproof};
use mtg_engine_core::card::CardDefinition;

// Arboretum Elemental: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBORETUM_ELEMENTAL,
        "Arboretum Elemental",
        "{7}{G}{G}",
        &["Elemental"],
        7,
        5,
    )
    .with_keywords(&[Convoke, Hexproof])
}
