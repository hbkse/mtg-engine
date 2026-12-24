use crate::helpers::*;
use crate::ids::VISIONS_OF_BEYOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Visions of Beyond: Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead.
pub fn card() -> CardDefinition {
    // Rule 404.1: each player has their own graveyard.
    let a_graveyard_has_twenty = Condition::AmountAtLeast {
        amount: Amount::CountPlayers {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 20,
            }),
        },
        n: 1,
    };
    CardDefinition::instant(VISIONS_OF_BEYOND, "Visions of Beyond", "{U}").spell(
        vec![],
        Effect::if_else(a_graveyard_has_twenty, Effect::draw(3), Effect::draw(1)),
    )
}
