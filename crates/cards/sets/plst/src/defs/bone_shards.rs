use crate::ids::BONE_SHARDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bone Shards: As an additional cost to cast this spell, sacrifice a creature or discard a card.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONE_SHARDS, "Bone Shards", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrDiscard {
            sacrifice: ObjectFilter::creature().you_control(),
            discard: ObjectFilter::card_in_hand(),
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
}
