use crate::helpers::*;
use crate::ids::SURGE_OF_THOUGHTWEFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Surge of Thoughtweft: Creatures you control get +1/+1 until end of turn. If you control a Kithkin, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_THOUGHTWEFT, "Surge of Thoughtweft", "{1}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Kithkin"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                // Rule 109.2: any Kithkin permanent counts.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Kithkin")),
                    Effect::draw(1),
                ),
            ]),
        )
}
