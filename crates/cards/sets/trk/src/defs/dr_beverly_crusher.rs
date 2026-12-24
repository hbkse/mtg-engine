use crate::ids::DR_BEVERLY_CRUSHER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Dr. Beverly Crusher: If you gaining life causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// Whenever you gain life, put a +1/+1 counter on Dr. Crusher.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DR_BEVERLY_CRUSHER,
        "Dr. Beverly Crusher",
        "{2}{W}",
        &["Human", "Doctor"],
        2,
        2,
    )
    .legendary()
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::life_gained(Who::You),
        ),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Dr. Crusher."),
    )
}
