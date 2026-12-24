use crate::ids::SIMOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Simoon: Simoon deals 1 damage to each creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIMOON, "Simoon", "{R}{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(
                ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(0)),
            ),
            amount: Amount::Fixed(1),
        },
    )
}
