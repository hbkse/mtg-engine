use crate::ids::WRATH_OF_GOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wrath of God: Destroy all creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WRATH_OF_GOD, "Wrath of God", "{2}{W}{W}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
    )
}
