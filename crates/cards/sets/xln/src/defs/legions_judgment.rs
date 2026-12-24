use crate::ids::LEGIONS_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legion's Judgment: Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LEGIONS_JUDGMENT, "Legion's Judgment", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::Destroy(Objects::Target(0)),
    )
}
