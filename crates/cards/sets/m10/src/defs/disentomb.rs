use crate::helpers::*;
use crate::ids::DISENTOMB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Disentomb: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISENTOMB, "Disentomb", "{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
