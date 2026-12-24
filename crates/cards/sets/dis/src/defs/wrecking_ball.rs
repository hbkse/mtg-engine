use crate::ids::WRECKING_BALL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wrecking Ball: Destroy target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRECKING_BALL, "Wrecking Ball", "{2}{B}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
