use crate::ids::FORCED_LANDING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forced Landing: Put target creature with flying on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCED_LANDING, "Forced Landing", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: mtg_engine_core::effect::LibraryPosition::Bottom,
        },
    )
}
