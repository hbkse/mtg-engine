use crate::ids::ELITE_JAVELINEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elite Javelineer: Whenever this creature blocks, it deals 1 damage to target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_JAVELINEER,
        "Elite Javelineer",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever this creature blocks, it deals 1 damage to target attacking creature.",
        ),
    )
}
