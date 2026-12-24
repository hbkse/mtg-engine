use crate::ids::SPITEFUL_BLOW;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiteful Blow: Destroy target creature and target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPITEFUL_BLOW, "Spiteful Blow", "{4}{B}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).separate_word(),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
