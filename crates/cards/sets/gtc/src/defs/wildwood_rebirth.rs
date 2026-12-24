use crate::helpers::*;
use crate::ids::WILDWOOD_REBIRTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wildwood Rebirth: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILDWOOD_REBIRTH, "Wildwood Rebirth", "{1}{G}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
