use crate::helpers::*;
use crate::ids::INFECTIOUS_BITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Infectious Bite: Target creature you control deals damage equal to its power to target creature you don't control. Each opponent gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFECTIOUS_BITE, "Infectious Bite", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            deals_its(0, 1, Quantity::Power),
            Effect::poison_counters(PlayerRef::EachOpponent, 1),
        ]),
    )
}
