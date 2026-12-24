use crate::ids::AETHER_SHOCKWAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aether Shockwave: Choose one —
// • Tap all Spirits.
// • Tap all non-Spirit creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHER_SHOCKWAVE, "Aether Shockwave", "{3}{W}").modal(vec![
        (
            vec![],
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent().subtype("Spirit"),
            )),
        ),
        (
            vec![],
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().not_subtype("Spirit"),
            )),
        ),
    ])
}
