use crate::helpers::*;
use crate::ids::SLASH_THE_RANKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slash the Ranks: Destroy all creatures and planeswalkers except for commanders.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLASH_THE_RANKS, "Slash the Ranks", "{3}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            creature_or_planeswalker().except(ObjectFilter::permanent().commander()),
        )),
    )
}
