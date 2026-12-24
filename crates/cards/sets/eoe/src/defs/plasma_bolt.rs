use crate::ids::PLASMA_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Plasma Bolt: Plasma Bolt deals 2 damage to any target.
// Void — Plasma Bolt deals 3 damage instead if a nonland permanent left the battlefield this turn or a spell was warped this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLASMA_BOLT, "Plasma Bolt", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::If {
            condition: Condition::void(),
            then: Box::new(Effect::damage(3, 0)),
            otherwise: Some(Box::new(Effect::damage(2, 0))),
        },
    )
}
