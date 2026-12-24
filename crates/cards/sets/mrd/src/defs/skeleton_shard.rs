use crate::helpers::*;
use crate::ids::SKELETON_SHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Skeleton Shard: {3}, {T} or {B}, {T}: Return target artifact creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKELETON_SHARD, "Skeleton Shard", "{3}")
.with_ability(Ability::activated(shard_cost("{B}"), vec![TargetSpec::object(creature_card_in_your_graveyard().with(Predicate::Type(vec![CardType::Artifact])))], Effect::ReturnToHand(Objects::Target(0))).with_text("{3}, {T} or {B}, {T}: Return target artifact creature card from your graveyard to your hand."))
}
