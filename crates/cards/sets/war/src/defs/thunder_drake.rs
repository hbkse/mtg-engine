use crate::ids::THUNDER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thunder Drake: Flying
// Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDER_DRAKE,
        "Thunder Drake",
        "{3}{U}",
        &["Elemental", "Drake"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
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
