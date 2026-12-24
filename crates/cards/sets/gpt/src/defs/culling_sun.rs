use crate::ids::CULLING_SUN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Culling Sun: Destroy each creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CULLING_SUN, "Culling Sun", "{2}{W}{W}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().max_mana_value(3),
        )),
    )
}
