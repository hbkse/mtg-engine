use crate::ids::BLOODBOND_VAMPIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloodbond Vampire: Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBOND_VAMPIRE,
        "Bloodbond Vampire",
        "{2}{B}{B}",
        &["Vampire", "Shaman", "Ally"],
        3,
        3,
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
