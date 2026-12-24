use crate::ids::SIEGE_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Siege Wurm: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIEGE_WURM, "Siege Wurm", "{5}{G}{G}", &["Wurm"], 5, 5)
        .with_keywords(&[Keyword::Convoke, Keyword::Trample])
}
