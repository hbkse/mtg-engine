use crate::ids::RISE_OF_THE_DEATHBRINGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rise of the Deathbringer: Choose one — • Draw cards equal to the greatest power among creatures you control. You lose life equal to the number of cards drawn this way. • All creatures get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        RISE_OF_THE_DEATHBRINGER,
        "Rise of the Deathbringer",
        "{4}{B}",
    )
    .modal(vec![
        (
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::GreatestPower,
                    },
                }
                .named("drawn"),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("drawn"),
                },
            ]),
        ),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
        ),
    ])
}
