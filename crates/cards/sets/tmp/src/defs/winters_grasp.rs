use crate::ids::WINTERS_GRASP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Winter's Grasp: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINTERS_GRASP, "Winter's Grasp", "{1}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
