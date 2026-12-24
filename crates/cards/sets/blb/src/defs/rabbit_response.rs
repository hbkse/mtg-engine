use crate::helpers::*;
use crate::ids::RABBIT_RESPONSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rabbit Response: Creatures you control get +2/+1 until end of turn. If you control a Rabbit, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RABBIT_RESPONSE, "Rabbit Response", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: mtg_engine_core::effect::Amount::Fixed(2),
                toughness: mtg_engine_core::effect::Amount::Fixed(1),
            },
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Rabbit").you_control()),
                Effect::scry(2),
            ),
        ]),
    )
}
