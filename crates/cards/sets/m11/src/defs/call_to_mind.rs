use crate::helpers::*;
use crate::ids::CALL_TO_MIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Call to Mind: Return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_TO_MIND, "Call to Mind", "{2}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
