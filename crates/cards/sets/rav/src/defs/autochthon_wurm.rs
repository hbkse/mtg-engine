use crate::ids::AUTOCHTHON_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Autochthon Wurm: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTOCHTHON_WURM,
        "Autochthon Wurm",
        "{10}{G}{G}{G}{W}{W}",
        &["Wurm"],
        9,
        14,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Trample])
}
