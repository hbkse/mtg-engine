use crate::ids::AETHER_SNAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aether Snap: Remove all counters from all permanents and exile all tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AETHER_SNAP, "Aether Snap", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RemoveAllCounters(Objects::Matching(ObjectFilter::permanent())),
            Effect::exile(Objects::Matching(ObjectFilter::permanent().token(true))),
        ]),
    )
}
