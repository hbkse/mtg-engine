use crate::ids::SAVAGE_GORGER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Savage Gorger: Flying
// At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on this creature. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVAGE_GORGER, "Savage Gorger", "{1}{B}{B}", &["Vampire"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::opponent_lost_life_this_turn(),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on this creature."),
        )
}
