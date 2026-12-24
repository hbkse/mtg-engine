use crate::ids::HAVENWOOD_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Havenwood Wurm: Flash (You may cast this spell any time you could cast an instant.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVENWOOD_WURM, "Havenwood Wurm", "{6}{G}", &["Wurm"], 5, 6)
        .with_keywords(&[Keyword::Flash, Keyword::Trample])
}
