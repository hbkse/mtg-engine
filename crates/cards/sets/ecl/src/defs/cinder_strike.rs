use crate::ids::CINDER_STRIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cinder Strike: As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a creature you control.)
// Cinder Strike deals 2 damage to target creature. It deals 4 damage to that creature instead if this spell's additional cost was paid.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CINDER_STRIKE, "Cinder Strike", "{R}")
        // Rule 118.8b: an optional additional cost.
        .with_ability(Ability::OptionalAdditionalCost(Cost::blight(1)))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::AdditionalCostPaid),
                    then: Box::new(Amount::Fixed(4)),
                    otherwise: Box::new(Amount::Fixed(2)),
                },
            },
        )
}
