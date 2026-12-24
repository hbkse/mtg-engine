use crate::ids::ELECTRICKERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Electrickery: Electrickery deals 1 damage to target creature you don't control.
// Overload {1}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTRICKERY, "Electrickery", "{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::damage(1, 0),
        )
        .with_overload(
            "{1}{R}",
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                amount: Amount::Fixed(1),
            },
        )
}
