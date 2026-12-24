use crate::ids::CACKLING_PROWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Cackling Prowler: Ward {2}. Morbid — At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACKLING_PROWLER,
        "Cackling Prowler",
        "{3}{G}",
        &["Hyena", "Rogue"],
        4,
        3,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::creature_died_this_turn(),
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("Morbid — At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature."))
}
