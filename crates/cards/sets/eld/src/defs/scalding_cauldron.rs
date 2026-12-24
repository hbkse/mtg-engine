use crate::helpers::*;
use crate::ids::SCALDING_CAULDRON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scalding Cauldron: {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCALDING_CAULDRON, "Scalding Cauldron", "{1}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature."),
    )
}
