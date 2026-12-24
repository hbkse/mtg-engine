use crate::ids::KINDRED_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kindred Judgment: Choose a creature type. Destroy all creatures that aren't of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KINDRED_JUDGMENT, "Kindred Judgment", "{5}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().chosen_type()),
            )),
        ]),
    )
}
