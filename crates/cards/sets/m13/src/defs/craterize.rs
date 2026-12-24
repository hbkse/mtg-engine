use crate::ids::CRATERIZE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Craterize: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRATERIZE, "Craterize", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
