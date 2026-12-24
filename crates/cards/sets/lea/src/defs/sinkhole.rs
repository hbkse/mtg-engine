use crate::ids::SINKHOLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sinkhole: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINKHOLE, "Sinkhole", "{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
