use crate::helpers::*;
use crate::ids::IN_GARRUKS_WAKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// In Garruk's Wake: Destroy all creatures you don't control and all planeswalkers you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IN_GARRUKS_WAKE, "In Garruk's Wake", "{7}{B}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            creature_or_planeswalker().except(ObjectFilter::permanent().you_control()),
        )),
    )
}
