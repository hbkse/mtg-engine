use crate::helpers::*;
use crate::ids::MOLTEN_BLAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Molten Blast: Choose one —
// • Molten Blast deals 2 damage to target creature or planeswalker.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOLTEN_BLAST, "Molten Blast", "{2}{R}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
