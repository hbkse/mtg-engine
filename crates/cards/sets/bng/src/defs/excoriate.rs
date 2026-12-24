use crate::ids::EXCORIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Excoriate: Exile target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXCORIATE, "Excoriate", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::exile(Objects::Target(0)),
    )
}
