use crate::helpers::*;
use crate::ids::PEARL_SHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pearl Shard: {3}, {T} or {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PEARL_SHARD, "Pearl Shard", "{3}")
.with_ability(Ability::activated(shard_cost("{W}"), vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(DamageTo::Target(0), Amount::Fixed(2))).with_text("{3}, {T} or {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn."))
}
