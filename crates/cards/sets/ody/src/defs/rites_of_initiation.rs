use crate::helpers::*;
use crate::ids::RITES_OF_INITIATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rites of Initiation: Discard any number of cards at random. Creatures you control get +1/+0 until end of turn for each card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITES_OF_INITIATION, "Rites of Initiation", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumber {
                min: 0,
                max: Some(count(ObjectFilter::card_in_hand().you_own())),
            },
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::ChosenNumber,
            }
            .named("discarded"),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::named("discarded"),
                toughness: Amount::Fixed(0),
            },
        ]),
    )
}
