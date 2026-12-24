use crate::ids::FANG_OF_SHIGEKI;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::{CardDefinition, CardType};

// Fang of Shigeki: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_OF_SHIGEKI,
        "Fang of Shigeki",
        "{G}",
        &["Snake", "Ninja"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Deathtouch])
}
