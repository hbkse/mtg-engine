use crate::helpers::*;
use crate::ids::EXPLOSIVE_APPARATUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Explosive Apparatus: {3}, {T}, Sacrifice this artifact: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPLOSIVE_APPARATUS, "Explosive Apparatus", "{1}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            // The sacrificed artifact deals the damage as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{3}, {T}, Sacrifice this artifact: It deals 2 damage to any target."),
    )
}
