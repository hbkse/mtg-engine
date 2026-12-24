use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

/// A Munitions token: a colorless artifact token named Munitions with
/// "When this token leaves the battlefield, it deals 2 damage to any
/// target."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Munitions", &[]).with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this token leaves the battlefield, it deals 2 damage to any target."),
    )
}
