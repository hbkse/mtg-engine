use crate::ids::OFF_BALANCE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Off Balance: Target creature can't attack or block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OFF_BALANCE, "Off Balance", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
    )
}
