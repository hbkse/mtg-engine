use crate::ids::VASHTA_NERADA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Vashta Nerada: Indestructible
// Shadow (This creature can block or be blocked by only creatures with shadow.)
// Morbid — At the beginning of each end step, if a creature died this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VASHTA_NERADA, "Vashta Nerada", "{2}{B}", &["Alien", "Horror"], 1, 1)
        .with_keywords(&[Keyword::Indestructible, Keyword::Shadow])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::creature_died_this_turn(),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Morbid — At the beginning of each end step, if a creature died this turn, put a +1/+1 counter on this creature."),
        )
}
