use crate::ids::TRAILBLAZER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trailblazer: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAILBLAZER, "Trailblazer", "{2}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
    )
}
