use crate::ids::LAVA_FLOW;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lava Flow: Destroy target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_FLOW, "Lava Flow", "{3}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
