use crate::ids::SHARD_VOLLEY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shard Volley: As an additional cost to cast this spell, sacrifice a land.
// Shard Volley deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHARD_VOLLEY, "Shard Volley", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
