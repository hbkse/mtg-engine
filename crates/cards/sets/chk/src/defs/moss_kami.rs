use crate::ids::MOSS_KAMI;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moss Kami: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOSS_KAMI, "Moss Kami", "{5}{G}", &["Spirit"], 5, 5)
        .with_keywords(&[Keyword::Trample])
}
