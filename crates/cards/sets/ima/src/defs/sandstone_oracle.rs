use crate::helpers::*;
use crate::ids::SANDSTONE_ORACLE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sandstone Oracle: Flying
// When this creature enters, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    let hand = |whose: ControllerFilter| count(ObjectFilter::card_in_hand().owned_by(whose));
    CardDefinition::creature(SANDSTONE_ORACLE, "Sandstone Oracle", "{7}", &["Sphinx"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // The opponent is the only one to choose (rule 102.2).
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Minus(
                    Box::new(hand(ControllerFilter::Opponent)),
                    Box::new(hand(ControllerFilter::You)),
                ),
            })
            .with_text("When this creature enters, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference."),
        )
}
