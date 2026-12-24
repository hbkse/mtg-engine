use crate::helpers::*;
use crate::ids::RETURN_TO_BATTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Return to Battle: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETURN_TO_BATTLE, "Return to Battle", "{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
