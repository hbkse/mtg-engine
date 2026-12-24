use crate::helpers::*;
use crate::ids::ROT_SHAMBLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rot Shambler: Whenever another creature you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_SHAMBLER, "Rot Shambler", "{1}{G}", &["Fungus"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text(
                "Whenever another creature you control dies, put a +1/+1 counter on this creature.",
            ),
        )
}
