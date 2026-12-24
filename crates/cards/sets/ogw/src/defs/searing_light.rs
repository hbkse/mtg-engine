use crate::ids::SEARING_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Searing Light: Destroy target attacking or blocking creature with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_LIGHT, "Searing Light", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().in_combat().max_power(2),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
