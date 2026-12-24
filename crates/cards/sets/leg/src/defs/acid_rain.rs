use crate::ids::ACID_RAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Acid Rain: Destroy all Forests.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACID_RAIN, "Acid Rain", "{3}{U}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Forest"),
        )),
    )
}
