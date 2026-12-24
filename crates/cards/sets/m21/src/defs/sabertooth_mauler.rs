use crate::ids::SABERTOOTH_MAULER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Sabertooth Mauler: At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature and untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABERTOOTH_MAULER,
        "Sabertooth Mauler",
        "{3}{G}",
        &["Cat"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::Untap(Objects::This),
            ]),
        )
        .with_text("At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature and untap it."),
    )
}
