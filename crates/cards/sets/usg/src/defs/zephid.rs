use crate::ids::ZEPHID;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zephid: Flying
// Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHID, "Zephid", "{4}{U}{U}", &["Illusion"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_keywords(&[Keyword::Shroud])
}
