use crate::ids::TRIP_WIRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trip Wire: Destroy target creature with horsemanship.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRIP_WIRE, "Trip Wire", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Horsemanship),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
