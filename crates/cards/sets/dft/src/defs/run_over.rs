use crate::helpers::*;
use crate::ids::RUN_OVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Run Over: This spell costs {1} less to cast if it targets a Mount or Vehicle you control.
// Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_OVER, "Run Over", "{1}{G}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: mount_or_vehicle().you_control(),
            }),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            deals_its(0, 1, Quantity::Power),
        )
}
