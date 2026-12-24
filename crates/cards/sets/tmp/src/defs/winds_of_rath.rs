use crate::ids::WINDS_OF_RATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Winds of Rath: Destroy all creatures that aren't enchanted. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINDS_OF_RATH, "Winds of Rath", "{3}{W}{W}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::creature().enchanted(false),
        )),
    )
}
