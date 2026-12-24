use crate::helpers::*;
use crate::ids::RETURN_OF_THE_WILDSPEAKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Return of the Wildspeaker: Choose one —
// • Draw cards equal to the greatest power among non-Human creatures you control.
// • Non-Human creatures you control get +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    let non_humans = || creatures_you_control().not_subtype("Human");
    CardDefinition::instant(
        RETURN_OF_THE_WILDSPEAKER,
        "Return of the Wildspeaker",
        "{4}{G}",
    )
    .modal(vec![
        (
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(non_humans()),
                    what: Aggregate::GreatestPower,
                },
            },
        ),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(non_humans()),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ),
    ])
}
