use crate::ids::REPEL_CALAMITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repel Calamity: Destroy target creature with power or toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEL_CALAMITY, "Repel Calamity", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().min_power(4),
            ObjectFilter::creature().min_toughness(4),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
