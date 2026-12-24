use crate::ids::BEYOND_THE_QUIET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Beyond the Quiet: Exile all creatures and Spacecraft.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEYOND_THE_QUIET, "Beyond the Quiet", "{3}{W}{W}").spell(
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().subtype("Spacecraft"),
        ]))),
    )
}
