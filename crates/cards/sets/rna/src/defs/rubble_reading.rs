use crate::ids::RUBBLE_READING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rubble Reading: Destroy target land. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUBBLE_READING, "Rubble Reading", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(2)]),
    )
}
