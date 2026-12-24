use crate::ids::BITE_DOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Bite Down: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BITE_DOWN, "Bite Down", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature_or_planeswalker().opponent_controls(),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Target(1),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
