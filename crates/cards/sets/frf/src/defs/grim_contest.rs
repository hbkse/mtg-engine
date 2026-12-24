use crate::helpers::*;
use crate::ids::GRIM_CONTEST;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grim Contest: Choose target creature you control and target creature an opponent controls. Each of those creatures deals damage equal to its toughness to the other.
pub fn card() -> CardDefinition {
    let toughness = |i: usize| Amount::Quantity {
        of: Objects::Target(i),
        what: Quantity::Toughness,
    };
    CardDefinition::instant(GRIM_CONTEST, "Grim Contest", "{1}{B}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: toughness(0),
            },
            Effect::DealDamage {
                from: Objects::Target(1),
                to: DamageTo::Target(0),
                amount: toughness(1),
            },
        ]),
    )
}
