use crate::ids::RETRIBUTION_OF_THE_MEEK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Retribution of the Meek: Destroy all creatures with power 4 or greater. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETRIBUTION_OF_THE_MEEK, "Retribution of the Meek", "{2}{W}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature().min_power(4))),
    )
}
