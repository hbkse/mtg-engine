use crate::helpers::*;
use crate::ids::NATURES_RESURGENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Nature's Resurgence: Each player draws a card for each creature card in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_RESURGENCE, "Nature's Resurgence", "{2}{G}{G}").spell(
        vec![],
        // Rule 121.2c: in APNAP order; drawing doesn't change the
        // graveyards, so each count is the same as at the start.
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::DrawCards {
                player: PlayerRef::ThatPlayer,
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::ThatPlayer),
                ),
            }),
        },
    )
}
