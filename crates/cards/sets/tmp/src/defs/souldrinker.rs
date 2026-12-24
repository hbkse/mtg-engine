use crate::ids::SOULDRINKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Souldrinker: Pay 3 life: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULDRINKER, "Souldrinker", "{3}{B}", &["Spirit"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::PayLife(3)],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Pay 3 life: Put a +1/+1 counter on this creature."),
    )
}
