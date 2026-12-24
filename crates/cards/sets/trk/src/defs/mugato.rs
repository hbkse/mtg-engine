use crate::ids::MUGATO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mugato: Reach, vigilance, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUGATO, "Mugato", "{3}{G}{G}", &["Ape", "Beast"], 6, 6)
        .with_keywords(&[Keyword::Reach, Keyword::Vigilance, Keyword::Deathtouch])
}
