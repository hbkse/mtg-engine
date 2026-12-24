use crate::ids::WING_SNARE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wing Snare: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WING_SNARE, "Wing Snare", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Flying),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
