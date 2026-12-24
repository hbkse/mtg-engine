use crate::ids::KOLINAHR_PRIEST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kolinahr Priest: Flash (You may cast this spell any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLINAHR_PRIEST,
        "Kolinahr Priest",
        "{2}{U}",
        &["Vulcan", "Monk"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
}
