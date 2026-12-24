use crate::helpers::*;
use crate::ids::OATH_OF_SCHOLARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Oath of Scholars: At the beginning of each player's upkeep, that player chooses target player who has more cards in hand than they do and is their opponent. The first player may discard their hand and draw three cards.
pub fn card() -> CardDefinition {
    let hand = |whose| count(ObjectFilter::card_in_hand().controlled_by(whose));
    CardDefinition::enchantment(OATH_OF_SCHOLARS, "Oath of Scholars", "{3}{U}").with_ability(oath(
        "At the beginning of each player's upkeep, that player chooses target player who has more cards in hand than they do and is their opponent. The first player may discard their hand and draw three cards.",
        hand(ControllerFilter::ThatPlayer),
        hand(ControllerFilter::ActivePlayer),
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(3),
                },
            ])),
        },
    ))
}
