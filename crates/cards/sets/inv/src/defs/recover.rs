use crate::helpers::*;
use crate::ids::RECOVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Recover: Return target creature card from your graveyard to your hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECOVER, "Recover", "{2}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
