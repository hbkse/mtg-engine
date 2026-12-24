use crate::ids::RAIN_OF_TEARS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rain of Tears: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAIN_OF_TEARS, "Rain of Tears", "{1}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
