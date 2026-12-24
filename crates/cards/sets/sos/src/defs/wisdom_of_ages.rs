use crate::helpers::*;
use crate::ids::WISDOM_OF_AGES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wisdom of Ages: Return all instant and sorcery cards from your graveyard to your hand. You have no maximum hand size for the rest of the game.
// Exile Wisdom of Ages.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WISDOM_OF_AGES, "Wisdom of Ages", "{4}{U}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(instant_or_sorcery_in_your_graveyard())),
            Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
            Effect::exile(Objects::This),
        ]),
    )
}
