use crate::ids::ROTFEASTER_MAGGOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rotfeaster Maggot: When this creature enters, exile target creature card from a graveyard. You gain life equal to that card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTFEASTER_MAGGOT,
        "Rotfeaster Maggot",
        "{4}{B}",
        &["Insect"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // The exiled card is followed into exile (rule 400.7j).
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, exile target creature card from a graveyard. You gain life equal to that card's toughness."),
    )
}
