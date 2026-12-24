use crate::ids::BULL_CERODON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bull Cerodon: Vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(BULL_CERODON, "Bull Cerodon", "{4}{R}{W}", &["Beast"], 5, 5)
        .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
}
