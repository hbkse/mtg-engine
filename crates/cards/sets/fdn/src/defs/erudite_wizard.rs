use crate::ids::ERUDITE_WIZARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Erudite Wizard: Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERUDITE_WIZARD,
        "Erudite Wizard",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
