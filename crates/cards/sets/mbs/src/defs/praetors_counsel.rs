use crate::ids::PRAETORS_COUNSEL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Praetor's Counsel: Return all cards from your graveyard to your hand. Exile Praetor's Counsel. You have no maximum hand size for the rest of the game.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRAETORS_COUNSEL, "Praetor's Counsel", "{5}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_own(),
            )),
            Effect::exile(Objects::This),
            Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
        ]),
    )
}
