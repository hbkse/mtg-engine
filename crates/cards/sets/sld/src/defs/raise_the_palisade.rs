use crate::ids::RAISE_THE_PALISADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Raise the Palisade: Choose a creature type. Return all creatures that aren't of the chosen type to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAISE_THE_PALISADE, "Raise the Palisade", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::creature().except(ObjectFilter::creature().chosen_type()),
            )),
        ]),
    )
}
