use crate::ids::SERRA_SPHINX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Serra Sphinx: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_SPHINX, "Serra Sphinx", "{3}{U}{U}", &["Sphinx"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
