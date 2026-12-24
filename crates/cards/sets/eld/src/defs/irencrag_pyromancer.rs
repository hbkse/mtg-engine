use crate::ids::IRENCRAG_PYROMANCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Irencrag Pyromancer: Whenever you draw your second card each turn, this creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRENCRAG_PYROMANCER,
        "Irencrag Pyromancer",
        "{2}{R}",
        &["Human", "Wizard"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("Whenever you draw your second card each turn, this creature deals 3 damage to any target."),
    )
}
