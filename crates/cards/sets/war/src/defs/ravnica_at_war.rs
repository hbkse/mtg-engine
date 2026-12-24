use crate::ids::RAVNICA_AT_WAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ravnica at War: Exile all multicolored permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAVNICA_AT_WAR, "Ravnica at War", "{3}{W}").spell(
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::permanent().multicolored())),
    )
}
