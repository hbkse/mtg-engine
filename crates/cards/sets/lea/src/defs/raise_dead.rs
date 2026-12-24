use crate::helpers::*;
use crate::ids::RAISE_DEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Raise Dead: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAISE_DEAD, "Raise Dead", "{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
