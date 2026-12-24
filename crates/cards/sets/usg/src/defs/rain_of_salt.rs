use crate::ids::RAIN_OF_SALT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rain of Salt: Destroy two target lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAIN_OF_SALT, "Rain of Salt", "{4}{R}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                .different_from_target(0),
        ],
        Effect::Destroy(Objects::EachTarget),
    )
}
