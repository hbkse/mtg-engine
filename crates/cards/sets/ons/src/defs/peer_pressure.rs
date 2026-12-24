use crate::helpers::*;
use crate::ids::PEER_PRESSURE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Peer Pressure: Choose a creature type. If you control more creatures of that type than each other player, you gain control of all creatures of that type. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEER_PRESSURE, "Peer Pressure", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            // "More than each other player": more than the one opponent.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(of_that_type().you_control())),
                        Box::new(count(of_that_type().opponent_controls())),
                    ),
                    n: 1,
                },
                Effect::GainControl {
                    what: Objects::Matching(of_that_type()),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            ),
        ]),
    )
}

fn of_that_type() -> ObjectFilter {
    ObjectFilter::creature().chosen_type()
}
