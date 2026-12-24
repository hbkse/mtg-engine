use crate::ids::SUNBLADE_ANGEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sunblade Angel: Flying, first strike, vigilance, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNBLADE_ANGEL, "Sunblade Angel", "{5}{W}", &["Angel"], 3, 3)
        .with_keywords(&[
            Keyword::Flying,
            Keyword::FirstStrike,
            Keyword::Vigilance,
            Keyword::Lifelink,
        ])
}
