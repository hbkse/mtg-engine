use crate::ids::HAVOC_JESTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Havoc Jester: Whenever you sacrifice a permanent, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVOC_JESTER, "Havoc Jester", "{4}{R}", &["Devil"], 5, 5).with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever you sacrifice a permanent, this creature deals 1 damage to any target.",
        ),
    )
}
