use crate::ids::STONE_RAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone Rain: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STONE_RAIN, "Stone Rain", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
