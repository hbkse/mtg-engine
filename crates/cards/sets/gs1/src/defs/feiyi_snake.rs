use crate::ids::FEIYI_SNAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Feiyi Snake: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEIYI_SNAKE, "Feiyi Snake", "{1}{G}", &["Snake"], 2, 1)
        .with_keywords(&[Keyword::Reach])
}
