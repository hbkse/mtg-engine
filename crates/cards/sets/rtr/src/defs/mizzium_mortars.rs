use crate::ids::MIZZIUM_MORTARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mizzium Mortars: Mizzium Mortars deals 4 damage to target creature you don't control.
// Overload {3}{R}{R}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIZZIUM_MORTARS, "Mizzium Mortars", "{1}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::damage(4, 0),
        )
        .with_overload(
            "{3}{R}{R}{R}",
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                amount: Amount::Fixed(4),
            },
        )
}
