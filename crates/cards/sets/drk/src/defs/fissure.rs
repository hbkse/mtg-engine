use crate::ids::FISSURE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fissure: Destroy target creature or land. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FISSURE, "Fissure", "{3}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
        )],
        // Rule 701.19c: it can't be regenerated.
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
