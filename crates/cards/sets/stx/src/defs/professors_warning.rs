use crate::helpers::*;
use crate::ids::PROFESSORS_WARNING;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Professor's Warning: Choose one —
// • Put a +1/+1 counter on target creature.
// • Target creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROFESSORS_WARNING, "Professor's Warning", "{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ),
    ])
}
