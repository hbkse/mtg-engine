use crate::ids::GUARDIAN_OF_VITU_GHAZI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Guardian of Vitu-Ghazi: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_VITU_GHAZI,
        "Guardian of Vitu-Ghazi",
        "{6}{G}{W}",
        &["Elemental"],
        4,
        7,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Vigilance])
}
