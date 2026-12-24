use crate::ids::ELFHAME_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elfhame Wurm: Vigilance, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELFHAME_WURM, "Elfhame Wurm", "{4}{G}", &["Wurm"], 5, 4)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
}
