use crate::ids::PYROMATICS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pyromatics: Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Pyromatics deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PYROMATICS, "Pyromatics", "{1}{R}")
        .with_ability(Ability::replicate("{1}{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
