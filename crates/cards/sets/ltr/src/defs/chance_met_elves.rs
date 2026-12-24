use crate::ids::CHANCE_MET_ELVES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chance-Met Elves: Whenever you scry, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCE_MET_ELVES,
        "Chance-Met Elves",
        "{2}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever you scry, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
