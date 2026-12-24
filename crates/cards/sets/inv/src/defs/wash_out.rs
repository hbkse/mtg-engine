use crate::ids::WASH_OUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wash Out: Return all permanents of the color of your choice to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WASH_OUT, "Wash Out", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().chosen_color())),
        ]),
    )
}
