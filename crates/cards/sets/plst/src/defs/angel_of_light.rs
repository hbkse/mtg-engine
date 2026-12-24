use crate::ids::ANGEL_OF_LIGHT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Angel of Light: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_LIGHT, "Angel of Light", "{4}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
