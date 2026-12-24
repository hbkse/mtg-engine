use crate::ids::BOULDER_DASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Amount, DamageTo, Objects};
use mtg_engine_core::target::TargetSpec;

// Boulder Dash: Boulder Dash deals 2 damage to any target and 1 damage to any other target.
pub fn card() -> CardDefinition {
    // The two targets are one instance of the word "target" (the second is
    // "any other target"), so they must be different (rule 115.3).
    CardDefinition::sorcery(BOULDER_DASH, "Boulder Dash", "{1}{R}").spell(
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
