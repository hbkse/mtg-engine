use crate::helpers::*;
use crate::ids::BLOSSOMING_WREATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Blossoming Wreath: You gain life equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOSSOMING_WREATH, "Blossoming Wreath", "{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            ),
        },
    )
}
