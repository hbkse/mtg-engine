use crate::ids::GREATER_WEREWOLF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Greater Werewolf: At end of combat, put a -0/-2 counter on each creature blocking or blocked by this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_WEREWOLF,
        "Greater Werewolf",
        "{4}{B}",
        &["Werewolf"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            // Rule 511.2: "at end of combat" triggers as the end of combat
            // step begins, while blocks still stand.
            Trigger::step_begins(Step::EndOfCombat, Who::Any),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
                counter: CounterKind::power_toughness(0, -2),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At end of combat, put a -0/-2 counter on each creature blocking or blocked by this creature."),
    )
}
