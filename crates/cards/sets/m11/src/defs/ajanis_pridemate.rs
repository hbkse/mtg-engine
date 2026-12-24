use crate::ids::AJANIS_PRIDEMATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ajani's Pridemate: Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AJANIS_PRIDEMATE,
        "Ajani's Pridemate",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
