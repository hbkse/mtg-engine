use crate::ids::PYROMANCERS_ASSAULT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyromancer's Assault: Whenever you cast your second spell each turn, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROMANCERS_ASSAULT, "Pyromancer's Assault", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("Whenever you cast your second spell each turn, this enchantment deals 2 damage to any target."),
        )
}
