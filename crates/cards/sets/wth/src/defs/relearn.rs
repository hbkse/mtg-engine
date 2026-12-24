use crate::helpers::*;
use crate::ids::RELEARN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Relearn: Return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELEARN, "Relearn", "{1}{U}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
