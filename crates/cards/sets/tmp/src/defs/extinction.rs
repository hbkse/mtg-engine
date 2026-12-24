use crate::ids::EXTINCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Extinction: Destroy all creatures of the creature type of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTINCTION, "Extinction", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().chosen_type())),
        ]),
    )
}
