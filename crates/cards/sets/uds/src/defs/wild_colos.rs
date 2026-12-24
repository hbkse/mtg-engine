use crate::ids::WILD_COLOS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wild Colos: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_COLOS, "Wild Colos", "{2}{R}", &["Goat", "Beast"], 2, 2)
        .with_keywords(&[Keyword::Haste])
}
