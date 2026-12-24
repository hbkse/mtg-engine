use crate::ids::CRUX_OF_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crux of Fate: Choose one —
// • Destroy all Dragon creatures.
// • Destroy all non-Dragon creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUX_OF_FATE, "Crux of Fate", "{3}{B}{B}").modal(vec![
        (
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().subtype("Dragon"),
            )),
        ),
        (
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_subtype("Dragon"),
            )),
        ),
    ])
}
