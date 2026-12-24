use crate::helpers::*;
use crate::ids::REROUTE_SYSTEMS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reroute Systems: Choose one —
// • Target artifact or creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
// • Reroute Systems deals 2 damage to target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REROUTE_SYSTEMS, "Reroute Systems", "{W}").modal(vec![
        (
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::damage(2, 0),
        ),
    ])
}
