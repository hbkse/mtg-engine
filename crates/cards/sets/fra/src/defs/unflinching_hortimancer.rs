use crate::ids::UNFLINCHING_HORTIMANCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unflinching Hortimancer: Ward {1}
// Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNFLINCHING_HORTIMANCER,
        "Unflinching Hortimancer",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
