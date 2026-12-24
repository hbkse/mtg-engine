use crate::ids::DAWN_GRYFF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dawn Gryff: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWN_GRYFF, "Dawn Gryff", "{2}{W}", &["Hippogriff"], 2, 2)
        .with_keywords(&[Keyword::Flying])
}
