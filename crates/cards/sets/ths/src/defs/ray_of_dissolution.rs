use crate::ids::RAY_OF_DISSOLUTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ray of Dissolution: Destroy target enchantment. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAY_OF_DISSOLUTION, "Ray of Dissolution", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
