use crate::ids::BOIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Boil: Destroy all Islands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOIL, "Boil", "{3}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Island"),
        )),
    )
}
