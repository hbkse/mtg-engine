use crate::ids::THAWBRINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thawbringer: When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THAWBRINGER,
        "Thawbringer",
        "{2}{G}",
        &["Insect", "Scout"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::surveil(1),
        )
        .with_text("When this creature enters or dies, surveil 1."),
    )
}
