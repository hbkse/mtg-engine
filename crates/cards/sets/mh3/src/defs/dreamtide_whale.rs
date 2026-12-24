use crate::ids::DREAMTIDE_WHALE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dreamtide Whale: Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// Whenever a player casts their second spell each turn, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMTIDE_WHALE,
        "Dreamtide Whale",
        "{2}{U}",
        &["Whale"],
        7,
        5,
    )
    .vanishing(Some(2))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 2),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever a player casts their second spell each turn, proliferate."),
    )
}
