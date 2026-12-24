use crate::ids::FILTER_OUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Filter Out: Return all noncreature, nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FILTER_OUT, "Filter Out", "{1}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent()
                .not_type(CardType::Creature)
                .not_type(CardType::Land),
        )),
    )
}
