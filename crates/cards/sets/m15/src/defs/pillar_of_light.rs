use crate::ids::PILLAR_OF_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pillar of Light: Exile target creature with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PILLAR_OF_LIGHT, "Pillar of Light", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_toughness(4),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
