use crate::ids::PLUMMET;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plummet: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLUMMET, "Plummet", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Flying),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
