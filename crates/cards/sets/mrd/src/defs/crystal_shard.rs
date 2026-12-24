use crate::helpers::*;
use crate::ids::CRYSTAL_SHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Crystal Shard: {3}, {T} or {U}, {T}: Return target creature to its owner's hand unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYSTAL_SHARD, "Crystal Shard", "{3}")
.with_ability(Ability::activated(shard_cost("{U}"), vec![TargetSpec::creature()], Effect::PayOrElse { payer: PlayerRef::ControllerOfTarget(0), cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 }, then: None, otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))) }).with_text("{3}, {T} or {U}, {T}: Return target creature to its owner's hand unless its controller pays {1}."))
}
