use crate::helpers::*;
use crate::ids::MACABRE_WALTZ;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Macabre Waltz: Return up to two target creature cards from your graveyard to your hand, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MACABRE_WALTZ, "Macabre Waltz", "{1}{B}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
            discard_for(1, PlayerRef::Controller),
        ]),
    )
}
