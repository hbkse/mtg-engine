use crate::ids::EAGLE_OF_THE_WATCH;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Eagle of the Watch: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAGLE_OF_THE_WATCH,
        "Eagle of the Watch",
        "{2}{W}",
        &["Bird"],
        2,
        1,
    )
    .with_keywords(&[Flying, Vigilance])
}
