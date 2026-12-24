use crate::helpers::*;
use crate::ids::HEARTWARMING_REDEMPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Heartwarming Redemption: Discard all the cards in your hand, then draw that many cards plus one. You gain life equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        HEARTWARMING_REDEMPTION,
        "Heartwarming Redemption",
        "{2}{R}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            }
            .named("discarded"),
            // "That many plus one": the number discarded (rule 608.2c).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::card_in_hand().you_own()),
            },
        ]),
    )
}
