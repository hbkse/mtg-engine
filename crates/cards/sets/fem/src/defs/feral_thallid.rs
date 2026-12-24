use crate::helpers::*;
use crate::ids::FERAL_THALLID;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Feral Thallid: At the beginning of your upkeep, put a spore counter on this creature.
// Remove three spore counters from this creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_THALLID,
        "Feral Thallid",
        "{3}{G}{G}{G}",
        &["Fungus"],
        6,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, named("spore"), 1),
        )
        .with_text("At the beginning of your upkeep, put a spore counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("spore"),
                count: 3,
            }],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Remove three spore counters from this creature: Regenerate this creature."),
    )
}
