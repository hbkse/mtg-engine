use crate::ids::LANTERN_KAMI;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lantern Kami: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(LANTERN_KAMI, "Lantern Kami", "{W}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Flying])
}
