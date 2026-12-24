use crate::ids::WARY_WATCHDOG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wary Watchdog: When this creature enters or dies, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARY_WATCHDOG, "Wary Watchdog", "{1}{G}", &["Dog"], 3, 1).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::surveil(1),
        )
        .with_text("When this creature enters or dies, surveil 1."),
    )
}
