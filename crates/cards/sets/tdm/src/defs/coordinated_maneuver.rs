use crate::helpers::*;
use crate::ids::COORDINATED_MANEUVER;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coordinated Maneuver: Choose one —
// • Coordinated Maneuver deals damage equal to the number of creatures you control to target creature or planeswalker.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COORDINATED_MANEUVER, "Coordinated Maneuver", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
