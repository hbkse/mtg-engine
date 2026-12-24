use crate::helpers::*;
use crate::ids::BECOME_THE_AVALANCHE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Become the Avalanche: Draw a card for each creature you control with power 4 or greater. Then creatures you control get +X/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    let cards_in_hand = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::sorcery(BECOME_THE_AVALANCHE, "Become the Avalanche", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control().min_power(4)),
            },
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: cards_in_hand(),
                toughness: cards_in_hand(),
            },
        ]),
    )
}
