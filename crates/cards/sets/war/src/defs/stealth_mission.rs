use crate::helpers::*;
use crate::ids::STEALTH_MISSION;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stealth Mission: Put two +1/+1 counters on target creature you control. That creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEALTH_MISSION, "Stealth Mission", "{2}{U}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 2),
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        ]),
    )
}
