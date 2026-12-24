use crate::ids::EMERALD_ORYX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Emerald Oryx: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMERALD_ORYX, "Emerald Oryx", "{3}{G}", &["Antelope"], 2, 3)
        .with_keywords(&[Keyword::Forestwalk])
}
