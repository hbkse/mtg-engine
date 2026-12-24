use crate::ids::EXPEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Expel: Exile target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPEL, "Expel", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::exile(Objects::Target(0)),
    )
}
