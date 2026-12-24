use crate::ids::SCARLET_WITCH_WANDA_MAXIMOFF;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;

// Scarlet Witch, Wanda Maximoff: Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARLET_WITCH_WANDA_MAXIMOFF,
        "Scarlet Witch, Wanda Maximoff",
        "{2}{R}",
        &["Mutant", "Warlock", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
}
