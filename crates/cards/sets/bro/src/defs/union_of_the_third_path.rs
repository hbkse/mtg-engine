use crate::helpers::*;
use crate::ids::UNION_OF_THE_THIRD_PATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Union of the Third Path: Draw a card, then you gain life equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNION_OF_THE_THIRD_PATH, "Union of the Third Path", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::card_in_hand().you_control()),
            },
        ]),
    )
}
