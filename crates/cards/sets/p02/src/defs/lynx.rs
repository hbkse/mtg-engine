use crate::ids::LYNX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lynx: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LYNX, "Lynx", "{1}{G}", &["Cat"], 2, 1)
        .with_keywords(&[Keyword::Forestwalk])
}
