use crate::helpers::*;
use crate::ids::CINDER_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cinder Elemental: {X}{R}, {T}, Sacrifice this creature: It deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDER_ELEMENTAL,
        "Cinder Elemental",
        "{3}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{X}{R}, {T}, Sacrifice this creature: It deals X damage to any target."),
    )
}
