use crate::helpers::*;
use crate::ids::GERRARDS_WISDOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gerrard's Wisdom: You gain 2 life for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GERRARDS_WISDOM, "Gerrard's Wisdom", "{2}{W}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(ObjectFilter::card_in_hand().you_control())),
                2,
            ),
        },
    )
}
