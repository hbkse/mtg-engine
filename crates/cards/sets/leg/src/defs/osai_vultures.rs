use crate::helpers::*;
use crate::ids::OSAI_VULTURES;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Osai Vultures: Flying
// At the beginning of each end step, if a creature died this turn, put a carrion counter on this creature.
// Remove two carrion counters from this creature: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OSAI_VULTURES, "Osai Vultures", "{1}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::creature_died_this_turn(),
                vec![],
                put_counters(Objects::This, named("carrion"), 1),
            )
            .with_text("At the beginning of each end step, if a creature died this turn, put a carrion counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("carrion"),
                    count: 2,
                }],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Remove two carrion counters from this creature: This creature gets +1/+1 until end of turn."),
        )
}
