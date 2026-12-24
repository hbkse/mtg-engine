use crate::ids::ARC_TRAIL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arc Trail: Arc Trail deals 2 damage to any target and 1 damage to any other target.
pub fn card() -> CardDefinition {
    // The two targets are one instance of the word "target" (the second is
    // "any other target"), so they must be different (rule 115.3).
    CardDefinition::sorcery(ARC_TRAIL, "Arc Trail", "{1}{R}").spell(
        vec![TargetSpec::any_target(), TargetSpec::any_target()],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(2)),
                (DamageTo::Target(1), Amount::Fixed(1)),
            ],
        ),
    )
}
