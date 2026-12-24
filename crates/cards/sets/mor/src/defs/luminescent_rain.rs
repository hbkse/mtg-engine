use crate::helpers::*;
use crate::ids::LUMINESCENT_RAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Luminescent Rain: Choose a creature type. You gain 2 life for each permanent you control of that type.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUMINESCENT_RAIN, "Luminescent Rain", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            // Rule 109.2: permanents, Kindred ones included.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(count(ObjectFilter::permanent().chosen_type().you_control())),
                    2,
                ),
            },
        ]),
    )
}
