use crate::helpers::*;
use crate::ids::JAILBREAK_SCHEME;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Jailbreak Scheme: Spree (Choose one or more additional costs.)
// + {3} — Put a +1/+1 counter on target creature. It can't be blocked this turn.
// + {2} — Target artifact or creature's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JAILBREAK_SCHEME, "Jailbreak Scheme", "{U}").spree(vec![
        (
            "{3}",
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        ),
        (
            "{2}",
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChooses,
            },
        ),
    ])
}
