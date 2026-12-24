use crate::ids::GEIST_OF_THE_ARCHIVES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Geist of the Archives: Defender
// At the beginning of your upkeep, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_OF_THE_ARCHIVES,
        "Geist of the Archives",
        "{2}{U}",
        &["Spirit"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
            .with_text("At the beginning of your upkeep, scry 1."),
    )
}
