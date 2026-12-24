use crate::ids::GROTESQUE_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grotesque Demise: Exile target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GROTESQUE_DEMISE, "Grotesque Demise", "{2}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
        Effect::exile(Objects::Target(0)),
    )
}
