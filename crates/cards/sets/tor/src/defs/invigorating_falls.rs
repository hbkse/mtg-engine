use crate::helpers::*;
use crate::ids::INVIGORATING_FALLS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Invigorating Falls: You gain life equal to the number of creature cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVIGORATING_FALLS, "Invigorating Falls", "{2}{G}{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
        },
    )
}
