use crate::ids::GLIDER_KIDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Glider Kids: Flying
// When this creature enters, scry 1. (Look at the top card of your library. You may put it on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIDER_KIDS,
        "Glider Kids",
        "{2}{W}",
        &["Human", "Pilot", "Ally"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(1))
            .with_text("When this creature enters, scry 1."),
    )
}
