use crate::ids::ILLVOI_OPERATIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Illvoi Operative: Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLVOI_OPERATIVE,
        "Illvoi Operative",
        "{1}{U}",
        &["Jellyfish", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
