use crate::ids::EMPTY_THE_CATACOMBS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Empty the Catacombs: Each player returns all creature cards from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMPTY_THE_CATACOMBS, "Empty the Catacombs", "{3}{B}").spell(
        vec![],
        // Each card goes to its owner's hand: the graveyard it is in.
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )),
    )
}
