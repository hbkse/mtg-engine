use crate::ids::DINOSAUR_STAMPEDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dinosaur Stampede: Attacking creatures get +2/+0 until end of turn. Dinosaurs you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DINOSAUR_STAMPEDE, "Dinosaur Stampede", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
                Keyword::Trample,
            ),
        ]),
    )
}
