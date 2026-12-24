use crate::helpers::*;
use crate::ids::NEEDLETOOTH_RAPTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Needletooth Raptor: Enrage — Whenever this creature is dealt damage, it deals 5 damage to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLETOOTH_RAPTOR,
        "Needletooth Raptor",
        "{3}{R}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(5),
            },
        )
        .with_text("Enrage — Whenever this creature is dealt damage, it deals 5 damage to target creature an opponent controls."),
    )
}
