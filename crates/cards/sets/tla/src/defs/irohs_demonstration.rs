use crate::helpers::*;
use crate::ids::IROHS_DEMONSTRATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Iroh's Demonstration: Choose one —
// • Iroh's Demonstration deals 1 damage to each creature your opponents control.
// • Iroh's Demonstration deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IROHS_DEMONSTRATION, "Iroh's Demonstration", "{1}{R}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(opponents_creatures()),
                    amount: Amount::Fixed(1),
                },
            ),
            (vec![TargetSpec::creature()], Effect::damage(4, 0)),
        ])
}
