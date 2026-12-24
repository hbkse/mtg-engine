use crate::ids::SUMMARY_DISMISSAL;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Summary Dismissal: Exile all other spells and counter all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUMMARY_DISMISSAL, "Summary Dismissal", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::spell().other())),
            Effect::counter_all(None, Some(Who::Any)),
        ]),
    )
}
