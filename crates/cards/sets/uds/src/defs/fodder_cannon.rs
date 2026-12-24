use crate::helpers::*;
use crate::ids::FODDER_CANNON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fodder Cannon: {4}, {T}, Sacrifice a creature: This artifact deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FODDER_CANNON, "Fodder Cannon", "{4}").with_ability(
        Ability::activated(
            vec![
                mana("{4}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
        .with_text(
            "{4}, {T}, Sacrifice a creature: This artifact deals 4 damage to target creature.",
        ),
    )
}
