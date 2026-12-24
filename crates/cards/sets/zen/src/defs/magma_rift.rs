use crate::ids::MAGMA_RIFT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magma Rift: As an additional cost to cast this spell, sacrifice a land.
// Magma Rift deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAGMA_RIFT, "Magma Rift", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
