use crate::helpers::{creatures_you_control, mana, plus_one_counter_on};
use crate::ids::EXPANDING_OOZE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Expanding Ooze: {B}{G}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever this creature attacks, put a +1/+1 counter on target modified creature you control. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXPANDING_OOZE, "Expanding Ooze", "{1}{B}{G}", &["Ooze"], 3, 3)
        .with_ability(
            Ability::activated(vec![mana("{B}{G}")], vec![], Effect::adapt(1))
                .with_text("{B}{G}: Adapt 1."),
        )
        .with_ability(
            // Rule 700.9: modified.
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().modified(true))],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Whenever this creature attacks, put a +1/+1 counter on target modified creature you control."),
        )
}
