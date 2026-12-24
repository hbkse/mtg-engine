use crate::ids::PYROCONVERGENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pyroconvergence: Whenever you cast a multicolored spell, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROCONVERGENCE, "Pyroconvergence", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever you cast a multicolored spell, this enchantment deals 2 damage to any target."),
    )
}
