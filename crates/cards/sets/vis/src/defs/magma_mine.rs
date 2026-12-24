use crate::helpers::*;
use crate::ids::MAGMA_MINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Magma Mine: {4}: Put a pressure counter on this artifact.
// {T}, Sacrifice this artifact: It deals damage equal to the number of pressure counters on it to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGMA_MINE, "Magma Mine", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                put_counters(Objects::This, named("pressure"), 1),
            )
            .with_text("{4}: Put a pressure counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("pressure")),
                    },
                },
            )
            .with_text("{T}, Sacrifice this artifact: It deals damage equal to the number of pressure counters on it to any target."),
        )
}
