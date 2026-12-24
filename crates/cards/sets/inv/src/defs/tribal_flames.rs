use crate::helpers::*;
use crate::ids::TRIBAL_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tribal Flames: Domain — Tribal Flames deals X damage to any target, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRIBAL_FLAMES, "Tribal Flames", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: domain(),
        },
    )
}
