use crate::ids::CITYWIDE_BUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Citywide Bust: Destroy all creatures with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CITYWIDE_BUST, "Citywide Bust", "{1}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_toughness(4))),
    )
}
