use crate::helpers::*;
use crate::ids::ZEPHYR_SENTINEL;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zephyr Sentinel: Flash
// Flying
// When this creature enters, return up to one other target creature you control to its owner's hand. If it was a Soldier, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYR_SENTINEL, "Zephyr Sentinel", "{1}{U}", &["Human", "Soldier"], 2, 1)
        .with_keywords(&[Flash, Flying])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other()).optional()],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                    // Judged as it last existed on the battlefield.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("returned"),
                            filter: ObjectFilter::permanent().subtype("Soldier"),
                        },
                        plus_one_counter_on(Objects::This),
                    ),
                ]),
            )
            .with_text("When this creature enters, return up to one other target creature you control to its owner's hand. If it was a Soldier, put a +1/+1 counter on this creature."),
        )
}
