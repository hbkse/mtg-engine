use crate::ids::BLOOD_CULTIST;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Cultist: {T}: This creature deals 1 damage to target creature.
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_CULTIST,
        "Blood Cultist",
        "{1}{B}{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
    )
}
