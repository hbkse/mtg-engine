use crate::helpers::*;
use crate::ids::CRATERS_CLAWS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crater's Claws: Crater's Claws deals X damage to any target.
// Ferocious — Crater's Claws deals X plus 2 damage instead if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRATERS_CLAWS, "Crater's Claws", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::IfElse {
                condition: Box::new(ferocious()),
                then: Box::new(Amount::Plus(Box::new(Amount::X), 2)),
                otherwise: Box::new(Amount::X),
            },
        },
    )
}
