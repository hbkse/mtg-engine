use crate::helpers::*;
use crate::ids::DREAM_BEAVERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dream Beavers: Flying
// When this creature enters, each opponent loses 1 life and you gain 1 life. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_BEAVERS,
        "Dream Beavers",
        "{B}",
        &["Beaver", "Nightmare"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![drain(1), Effect::scry(1)]),
        )
        .with_text(
            "When this creature enters, each opponent loses 1 life and you gain 1 life. Scry 1.",
        ),
    )
}
