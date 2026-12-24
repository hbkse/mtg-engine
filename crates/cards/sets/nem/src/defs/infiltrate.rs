use crate::ids::INFILTRATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Infiltrate: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFILTRATE, "Infiltrate", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
    )
}
