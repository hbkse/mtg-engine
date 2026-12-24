use crate::helpers::*;
use crate::ids::CRISIS_OF_CONSCIENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crisis of Conscience: Choose one —
// • Destroy all tokens.
// • Destroy all nonland, nontoken permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRISIS_OF_CONSCIENCE, "Crisis of Conscience", "{4}{W}{W}").modal(vec![
        (
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().token(true))),
        ),
        (
            vec![],
            Effect::Destroy(Objects::Matching(nonland_permanent().token(false))),
        ),
    ])
}
