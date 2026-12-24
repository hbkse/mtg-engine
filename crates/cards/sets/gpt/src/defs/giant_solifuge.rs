use crate::ids::GIANT_SOLIFUGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Giant Solifuge: ({R/G} can be paid with either {R} or {G}.)
// Trample; haste; shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_SOLIFUGE,
        "Giant Solifuge",
        "{2}{R/G}{R/G}",
        &["Insect"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste, Keyword::Shroud])
}
