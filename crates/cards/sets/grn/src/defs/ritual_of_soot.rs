use crate::ids::RITUAL_OF_SOOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ritual of Soot: Destroy all creatures with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITUAL_OF_SOOT, "Ritual of Soot", "{2}{B}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().max_mana_value(3),
        )),
    )
}
