use crate::helpers::*;
use crate::ids::VENGEFUL_WARCHIEF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;

// Vengeful Warchief: Whenever you lose life for the first time each turn, put a +1/+1 counter on this creature. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_WARCHIEF,
        "Vengeful Warchief",
        "{4}{B}",
        &["Orc", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::life_lost(Who::You).nth(1)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you lose life for the first time each turn, put a +1/+1 counter on this creature."),
    )
}
