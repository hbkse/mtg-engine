use crate::helpers::*;
use crate::ids::TAIL_SLASH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tail Slash: Target creature you control deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAIL_SLASH, "Tail Slash", "{2}{R}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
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
