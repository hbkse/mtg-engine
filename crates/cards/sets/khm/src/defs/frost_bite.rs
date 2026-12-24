use crate::helpers::*;
use crate::ids::FROST_BITE;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Frost Bite: Frost Bite deals 2 damage to target creature or planeswalker. If you control three or more snow permanents, it deals 3 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FROST_BITE, "Frost Bite", "{R}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::IfElse {
                    condition: Box::new(control_at_least(
                        ObjectFilter::permanent().supertype(Supertype::Snow),
                        3,
                    )),
                    then: Box::new(Amount::Fixed(3)),
                    otherwise: Box::new(Amount::Fixed(2)),
                },
            },
        )
}
