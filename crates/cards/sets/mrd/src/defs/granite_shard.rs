use crate::helpers::*;
use crate::ids::GRANITE_SHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Granite Shard: {3}, {T} or {R}, {T}: This artifact deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRANITE_SHARD, "Granite Shard", "{3}").with_ability(
        Ability::activated(
            shard_cost("{R}"),
            vec![TargetSpec::any_target()],
            Effect::damage(1, DamageTo::Target(0)),
        )
        .with_text("{3}, {T} or {R}, {T}: This artifact deals 1 damage to any target."),
    )
}
