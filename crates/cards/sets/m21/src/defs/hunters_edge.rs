use crate::helpers::*;
use crate::ids::HUNTERS_EDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Hunter's Edge: Put a +1/+1 counter on target creature you control. Then that creature deals damage equal to its power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNTERS_EDGE, "Hunter's Edge", "{3}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![plus_counter(0), deals_its(0, 1, Quantity::Power)]),
    )
}
