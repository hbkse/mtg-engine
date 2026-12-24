use crate::ids::COLLAR_THE_CULPRIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Collar the Culprit: Destroy target creature with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLLAR_THE_CULPRIT, "Collar the Culprit", "{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_toughness(4),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
