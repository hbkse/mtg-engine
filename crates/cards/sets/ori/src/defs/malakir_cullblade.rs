use crate::ids::MALAKIR_CULLBLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Malakir Cullblade: Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAKIR_CULLBLADE,
        "Malakir Cullblade",
        "{1}{B}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.",
        ),
    )
}
